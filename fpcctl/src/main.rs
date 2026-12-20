// SPDX-License-Identifier: LGPL-2.1-or-later
#![forbid(unsafe_code)]
mod ledger;
use std::{
    env, fs,
    io::{self, Read},
    path::Path,
    process::{Command, ExitCode, Stdio},
};

const HELP: &str = "fpcctl (inventory | doctor | report) [--json]
fpcctl summary < ledger.csv
Read-only Arch diagnostics. report produces Markdown. summary accepts runner CSV on stdin.";
const WARNING: &str =
    "Experimental fingerprint matching: false acceptance reported. Use passwords.";

fn package(name: &str) -> Option<String> {
    let entries = fs::read_dir("/var/lib/pacman/local").ok()?;
    for entry in entries.flatten() {
        let filename = entry.file_name();
        if !filename.as_encoded_bytes().starts_with(name.as_bytes()) {
            continue;
        }
        let Ok(desc) = fs::read_to_string(entry.path().join("desc")) else {
            continue;
        };
        let mut lines = desc.lines();
        if lines.next() != Some("%NAME%") || lines.next() != Some(name) {
            continue;
        }
        lines.find(|l| *l == "%VERSION%")?;
        let v = lines.next()?;
        if !v.is_empty()
            && v.len() <= 80
            && v.bytes()
                .all(|c| c.is_ascii_alphanumeric() || b".-+:_~".contains(&c))
        {
            return Some(v.into());
        }
    }
    None
}

fn sensor() -> &'static str {
    let Ok(devices) = fs::read_dir("/sys/bus/usb/devices") else {
        return "unknown";
    };
    for d in devices.flatten() {
        let attr = |key| fs::read_to_string(d.path().join(key)).unwrap_or_default();
        if attr("idVendor").trim() == "10a5" && attr("idProduct").trim() == "9200" {
            return "present";
        }
    }
    "not detected"
}

fn output(bin: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(bin)
        .args(args)
        .env_clear()
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8(out.stdout).ok())?
}

// Inspect ELF metadata without executing the driver or activating D-Bus.
fn missing(dynamic: &str, exists: impl Fn(&str) -> bool) -> Option<Vec<String>> {
    let mut absent = vec![];
    let mut count = 0;
    for line in dynamic.lines().filter(|l| l.contains("(NEEDED)")) {
        let soname = line.split_once('[')?.1.strip_suffix(']')?;
        if !soname.starts_with("lib")
            || soname.len() > 128
            || !soname
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"._+-".contains(&c))
        {
            return None;
        }
        count += 1;
        if !exists(soname) {
            absent.push(soname.to_owned())
        }
    }
    (count > 0).then_some(absent)
}

fn stock_version(filename: &str) -> Option<&str> {
    let v = filename
        .strip_prefix("libfprint-")?
        .strip_suffix("-x86_64.pkg.tar.zst")?;
    let (version, release) = v.rsplit_once('-')?;
    let numeric = |s: &str| {
        s.split('.')
            .all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    };
    (v.len() <= 64 && numeric(version) && numeric(release)).then_some(v)
}

fn rollback(dir: &Path) -> String {
    let Ok(entries) = fs::read_dir(dir) else {
        return "cache unavailable".into();
    };
    let regular = |name: &str| {
        dir.join(name)
            .symlink_metadata()
            .is_ok_and(|m| m.is_file() && m.len() > 0)
    };
    let mut candidates = Vec::new();
    for entry in entries {
        let Ok(entry) = entry else {
            return "cache unavailable".into();
        };
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if let Some(v) = stock_version(name)
            && regular(name)
        {
            let sig = if regular(&format!("{name}.sig")) {
                "signature present"
            } else {
                "signature missing"
            };
            candidates.push(format!("{v} ({sig}, unverified)"));
        }
    }
    candidates.sort();
    if candidates.is_empty() {
        "no stock archive detected".into()
    } else {
        candidates.join("; ")
    }
}

fn diagnostics(mode: &str, json: bool) -> bool {
    let usb = sensor();
    let mut ok = usb == "present";
    let mut rows = Vec::new();
    let mut row =
        |id: &'static str, key: &'static str, value: &str| rows.push((id, key, value.to_owned()));
    row("usb_10a5_9200", "USB 10a5:9200", usb);
    let custom = package("libfprint-fpcmoh");
    let stock = package("libfprint");
    let driver = match (custom, stock) {
        (Some(v), None) => format!("libfprint-fpcmoh {v} (custom)"),
        (None, Some(v)) => format!("libfprint {v} (stock)"),
        (None, None) => {
            ok = false;
            "no recognized package".into()
        }
        _ => {
            ok = false;
            "multiple providers detected".into()
        }
    };
    row("provider", "libfprint provider", &driver);
    let daemon = package("fprintd");
    ok &= daemon.is_some();
    row(
        "fprintd",
        "fprintd",
        daemon.as_deref().unwrap_or("not detected"),
    );
    row(
        "opencv",
        "OpenCV",
        package("opencv").as_deref().unwrap_or("not detected"),
    );
    row(
        "rollback",
        "Stock cache",
        &rollback(Path::new("/var/cache/pacman/pkg")),
    );
    if mode != "inventory" {
        let state = output(
            "/usr/bin/systemctl",
            &["show", "fprintd.service", "-p", "ActiveState", "--value"],
        )
        .unwrap_or_default();
        let status = match state.trim() {
            "active" => "active",
            "inactive" => "inactive (may be idle)",
            "failed" => "failed",
            _ => "unknown or transitioning",
        };
        ok &= matches!(state.trim(), "active" | "inactive");
        row("service", "fprintd service", status);
        for (id, key, path) in [
            ("daemon_deps", "fprintd libraries", "/usr/lib/fprintd"),
            (
                "driver_deps",
                "libfprint libraries",
                "/usr/lib/libfprint-2.so.2",
            ),
        ] {
            let deps = output("/usr/bin/readelf", &["-dW", path])
                .and_then(|s| missing(&s, |lib| Path::new("/usr/lib").join(lib).is_file()));
            let result = match deps {
                Some(v) if v.is_empty() => "direct dependencies present".into(),
                Some(v) => {
                    ok = false;
                    format!("missing: {}", v.join(", "))
                }
                None => {
                    ok = false;
                    "unable to inspect".into()
                }
            };
            row(id, key, &result);
        }
    }
    let version = env!("CARGO_PKG_VERSION");
    if json {
        // All dynamic values above are constrained to printable ASCII without
        // quotes or backslashes. Escape delimiters as a second precaution.
        print!("{{\"version\":\"{version}\",\"mode\":\"{mode}\",\"ok\":{ok}");
        for (id, _, value) in rows {
            let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
            print!(",\"{id}\":\"{escaped}\"");
        }
        println!(",\"warning\":\"{WARNING}\"}}");
    } else {
        let status = if ok {
            "checks passed"
        } else {
            "attention required"
        };
        if mode == "report" {
            println!("## fpcctl {version} — {status}\n\n| Check | Result |\n|---|---|");
            for (_, key, value) in rows {
                println!("| {key} | {value} |")
            }
        } else {
            println!("fpcctl {version} · {mode} · {status}\n");
            for (_, key, value) in rows {
                println!("{key:20} {value}")
            }
        }
        println!("\nWarning: {WARNING}");
    }
    ok
}

#[test]
fn stock_cache_names() {
    assert_eq!(
        stock_version("libfprint-1.94.100-2-x86_64.pkg.tar.zst"),
        Some("1.94.100-2")
    );
    for name in [
        "libfprint-fpcmoh-1.2-3",
        "libfprint-debug-1-2",
        "libfprint-1.2-",
        "libfprint-1-2-3",
    ] {
        assert!(stock_version(&format!("{name}-x86_64.pkg.tar.zst")).is_none());
    }
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let cmd = args.next();
    let mode = cmd.as_deref().and_then(|s| s.to_str());
    let json = match args.next() {
        None => false,
        Some(flag)
            if flag == "--json"
                && matches!(mode, Some("inventory" | "doctor" | "report"))
                && args.next().is_none() =>
        {
            true
        }
        _ => {
            eprintln!("{HELP}");
            return ExitCode::from(2);
        }
    };
    match mode {
        Some(m @ ("inventory" | "doctor" | "report")) => {
            if diagnostics(m, json) {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Some("summary") => {
            let mut data = String::new();
            if io::stdin().take(65537).read_to_string(&mut data).is_ok()
                && data.len() <= 65536
                && let Some(summary) = ledger::summary(&data)
            {
                println!("{summary}\n{WARNING}");
                return ExitCode::SUCCESS;
            }
            eprintln!("Invalid or unsupported runner ledger (maximum 64 KiB).");
            ExitCode::from(2)
        }
        Some("--help" | "-h") | None if cmd.is_none() || mode.is_some() => {
            println!("{HELP}");
            ExitCode::SUCCESS
        }
        Some("--version") => {
            println!("fpcctl {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("{HELP}");
            ExitCode::from(2)
        }
    }
}

#[test]
fn opencv_upgrade() {
    let fixture =
        "(NEEDED) Shared library: [libopencv_core.so.500]\n(NEEDED) Shared library: [libc.so.6]";
    assert_eq!(
        missing(fixture, |s| s == "libc.so.6").unwrap(),
        ["libopencv_core.so.500"]
    );
    assert!(missing(fixture, |_| true).unwrap().is_empty());
    assert!(missing("(NEEDED) [lib/../../secret]", |_| true).is_none());
    assert!(missing("", |_| true).is_none());
}
