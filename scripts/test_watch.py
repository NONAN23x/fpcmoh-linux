import json
import os
import runpy
import unittest
from pathlib import Path
from unittest.mock import patch

watch = runpy.run_path(str(Path(__file__).with_name('check-upstream.py')))


class WatchTests(unittest.TestCase):
    def setUp(self):
        self.current = dict(watch['BASE'], recipe=watch['BASE']['mr_570_sha'])

    def test_changes(self):
        report = watch['report']
        body, failed = report(self.current, [], 'success', 'success')
        self.assertFalse(failed)
        self.assertIn('Checks passed', body)
        self.current.update(opencv='6', development_support='listed')
        body, failed = report(self.current, [], 'success', 'success')
        self.assertIn('Review changes', body)
        self.assertIn('Development list includes', body)
        self.assertTrue(report(self.current, [], 'failure', 'success')[1])
        self.assertTrue(report({}, ['!530'], 'success', 'success')[1])

    @patch.dict(os.environ, GITHUB_REPOSITORY='example/test')
    def test_issue_refresh(self):
        issue = dict(number=2, title=watch['TITLE'], body='July')
        comments = []

        def fake(*args):
            if args[0] == 'api' and len(args) == 2:
                return json.dumps([issue])
            if args[:2] == ('issue', 'comment'):
                comments.append(args[2])
            else:
                self.assertEqual(args[2], 'PATCH')
                issue['body'] = args[-1].removeprefix('body=')

        publish = watch['publish']
        with patch.dict(publish.__globals__, gh=fake):
            publish('first', 'run1')
            publish('first', 'run2')
            self.assertIn('run2', issue['body'])
            self.assertEqual(comments, ['2'])
            publish('changed', 'run3')
            self.assertEqual(comments, ['2', '2'])
