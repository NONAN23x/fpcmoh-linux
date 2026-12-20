#!/usr/bin/env python3
# SPDX-License-Identifier: LGPL-2.1-or-later
"""Read upstream metadata. Only the Actions reporting job uses --publish."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
BASE = json.loads((ROOT / 'packaging/upstream-baseline.json').read_text())
API = 'https://gitlab.freedesktop.org/api/v4/projects/'
TITLE = 'Upstream libfprint state changed'


def fetch(url):
    req = urllib.request.Request(url, headers={'User-Agent': 'fpcmoh-linux-watch'})
    with urllib.request.urlopen(req, timeout=20) as response:
        return response.read().decode()


def collect():
    current, failures = {}, []

    def check(name, reader):
        try:
            values = reader()
            for key, value in values.items():
                if not re.fullmatch(r'[A-Za-z0-9._:+~-]{1,100}', value):
                    raise ValueError(key)
            current.update(values)
        except (OSError, ValueError, KeyError, TypeError, AttributeError) as exc:
            failures.append(name)
            print(f'{name} unavailable ({type(exc).__name__})')

    def arch(repo, package, key):
        data = json.loads(fetch(f'https://archlinux.org/packages/{repo}/x86_64/{package}/json/'))
        return {key: f"{data['pkgver']}-{data['pkgrel']}"}

    def mr(number):
        data = json.loads(fetch(API + f'libfprint%2Flibfprint/merge_requests/{number}'))
        prefix = f'mr_{number}_'
        return {prefix + field: data[field] for field in
                ('sha', 'state', 'detailed_merge_status')} | {
                    prefix + 'notes': str(int(data['user_notes_count']))}

    def support():
        page = fetch('https://fprint.freedesktop.org/supported-devices.html').lower()
        ids = re.findall(r'<td>\s*([0-9a-f]{4}:[0-9a-f]{4})\s*</td>', page)
        if len(ids) < 50:
            raise ValueError('unrecognized device list')
        return {'development_support': 'listed' if '10a5:9200' in ids else 'absent'}

    check('libfprint', lambda: arch('extra', 'libfprint', 'arch_version'))
    check('opencv', lambda: arch('extra', 'opencv', 'opencv'))
    check('openssl', lambda: arch('core', 'openssl', 'openssl'))
    check('!530', lambda: mr(530))
    check('!570', lambda: mr(570))
    check('research', lambda: {'research': json.loads(fetch(
        API + 'ssubbotin%2Flibfprint/repository/branches/sigfm-benchmark-fpc1022'
    ))['commit']['id']})
    check('device list', support)
    check('recipe', lambda: {'recipe': re.search(
        r'^_commit=([0-9a-f]{40})$', (ROOT / 'packaging/libfprint-fpcmoh/PKGBUILD').read_text(),
        re.MULTILINE).group(1)})
    return current, failures


def report(current, failures, arch, research):
    baseline = BASE | {'recipe': BASE['mr_570_sha']}
    changes = [k for k in baseline if k in current and baseline[k] != current[k]]
    failed = bool(failures or arch != 'success' or research != 'success')
    status = '🔴 Check failed' if failed else '🟡 Review changes' if changes else '🟢 Checks passed'
    lines = ['## ' + status, '',
             '🔴 [False acceptance remains unresolved](https://gitlab.freedesktop.org/libfprint/libfprint/-/merge_requests/570#note_3640128). Use passwords and keep tests isolated.',
             '', f'Arch package and linkage — {arch}  ', f'Patched research build — {research}', '']
    if current.get('development_support') == 'listed':
        lines.append('🔵 Development list includes 10a5:9200. Verify released packages separately.')
    if failures:
        lines.append('Unavailable — ' + ', '.join(failures))
    if changes:
        lines.append('Changed from baseline — ' + ', '.join(changes))
    lines += ['', '| Signal | Baseline | Live |', '|---|---|---|']
    for key, value in baseline.items():
        lines.append(f"| {key} | {value} | {current.get(key, 'unknown')} |")
    lines += ['', '[!530](https://gitlab.freedesktop.org/libfprint/libfprint/-/merge_requests/530) · '
              '[!570](https://gitlab.freedesktop.org/libfprint/libfprint/-/merge_requests/570) · '
              '[Device list](https://fprint.freedesktop.org/supported-devices.html)']
    return '\n'.join(lines), failed


def gh(*args):
    return subprocess.check_output(['gh', *args], text=True)


def publish(body, url):
    marker = '<!-- upstream-watch ' + hashlib.sha256(body.encode()).hexdigest() + ' -->'
    new_body = f'{body}\n\n[Latest check]({url})\n{marker}'
    endpoint = 'repos/' + os.environ['GITHUB_REPOSITORY'] + '/issues'
    issues = json.loads(gh('api', endpoint + '?state=open&creator=github-actions%5Bbot%5D&per_page=100'))
    issue = next((i for i in issues if i['title'] == TITLE and 'pull_request' not in i), None)
    if not issue:
        gh('issue', 'create', '--title', TITLE, '--body', new_body)
        return
    number = str(issue['number'])
    gh('api', '--method', 'PATCH', endpoint + '/' + number, '-f', 'body=' + new_body)
    if marker not in issue['body']:
        summary = body.split('\n| Signal')[0]
        gh('issue', 'comment', number, '--body', f'{summary}\n[Run details]({url})')


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--publish', action='store_true')
    args = parser.parse_args()
    body, failed = report(*collect(), os.getenv('ARCH_RESULT', 'unchecked'),
                          os.getenv('RESEARCH_RESULT', 'unchecked'))
    print(body)
    if args.publish:
        with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as stream:
            print(body, file=stream)
        publish(body, f"https://github.com/{os.environ['GITHUB_REPOSITORY']}/actions/runs/{os.environ['GITHUB_RUN_ID']}")
    return int(failed)


if __name__ == '__main__':
    raise SystemExit(main())
