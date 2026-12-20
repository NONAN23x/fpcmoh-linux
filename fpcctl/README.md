# fpcctl

Standalone Arch Linux tool. No driver installation, authentication changes,
USB transfers, network access or enrollment. Use a regular user account.

- `fpcctl inventory`: USB ID presence via sysfs and installed package versions.
- `fpcctl doctor`: also check systemd state and direct ELF dependencies in
  /usr/lib. An idle service can be inactive. Does not test transitive dependencies,
  symbols, hardware operation or authentication safety.
- `fpcctl report`: same checks in Markdown. Review versions before sharing.
- `fpcctl summary < ledger.csv`: aggregate either Python runner's original
  plain CSV (64 KiB maximum, sequential attempts starting at 1, no quotes).
  Excludes unconfirmed attempts from match counts. Protocol errors and recoveries
  include excluded attempts. Counts reflect recorded labels, not proof of identity.

Append `--json` to inventory, doctor or report for a single JSON object.
`ok` reflects the selected checks only. Inventory checks USB and recognized
libfprint and fprintd packages. Cache and OpenCV entries are informational.
Stock cache detection looks for nonempty regular files in /var/cache/pacman/pkg
named libfprint-VERSION-RELEASE-x86_64.pkg.tar.zst (numeric dotted versions)
and adjacent .sig files. It does not validate signatures, compatibility or contents.
Exit 1 means a diagnostic failure; 2 means invalid input.
False acceptance remains unresolved. Prefer passwords.

From the repository root with GNU tar and Rust 1.88+:
```bash
tar --format=gnu --mtime=@0 --owner=0 --group=0 --mode=644 -czf packaging/fpcctl/fpcctl-0.2.0.tar.gz fpcctl/Cargo.toml fpcctl/Cargo.lock fpcctl/src/{main,ledger}.rs
makepkg -D packaging/fpcctl
```
The pinned checksum must match. The package contains only /usr/bin/fpcctl.
