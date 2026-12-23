# FPC1022 hardware pilot · 23 December 2026

On one Mi NoteBook Ultra, [libfprint !570 at 5796cc4e](https://gitlab.freedesktop.org/libfprint/libfprint/-/commit/5796cc4e5aa394bec8b1057350fc6088f449b489)
accepted 30/30 right-index touches and rejected 30/30 touches from the
same participant’s other nine fingers. **Threshold 50 remains provisional.**
This small pilot cannot establish authentication safety.

## Setup

- FPC Disum 10a5:9200, firmware previously identified as 11.26.1.44,
  CachyOS x86_64, OpenCV 5.1. Unmodified MR source, driver fpc1022,
  [one-to-one SIGFM](https://gitlab.freedesktop.org/libfprint/libfprint/-/commit/bce44e7ca274d1d79ae2b019d82acc9754c5c926).
- Isolated libfprint, direct verification outside fprintd and PAM.
  Five enrollment touches per session. Templates stayed in memory.
  A separate open/close and two-touch smoke test passed before the pilot.
- Alternating genuine and control prompts. Three control fingers had four
  trials each; six had three each. Finger identity was operator-reported.

## Results

| Enrollment | Genuine accepted | Controls rejected |
|---|---:|---:|
| First | 5/5 | 5/5 |
| Second | 25/25 | 25/25 |
| Total | 30/30 | 30/30 |

All genuine trials reached 50 before the fifth comparison. The first passing
scores ranged from 90 to 2,889,919 (median 10,344.5). They are not maxima
over the full enrollment. All 150 control comparisons scored zero; these
represent 30 touches, not 150 independent attempts.

The first attempt at trial 11 returned verification error code 2 after a
30-second break. The error domain was not recorded, so the cause is unknown.
It produced no decision and is excluded from the 60. After shortening breaks
to five seconds and adding bounded retries, the operator enrolled afresh
and resumed at 11. The second session finished without reported errors.
Temporary USB access was removed afterward.

No other participants, spoof tests or paired comparison against the previous
matcher. These results cannot isolate the effect of the new rule or be
compared directly with threshold-24 benchmarks. Use passwords for authentication.
Only aggregate results are published.

## Installed driver follow-up · 23 December 2026

After upgrading from 19f4bb5b to `1.94.100.fpc1022.g5796cc4e-1`, the
operator retained the right-index enrollment. `fprintd-verify` accepted
the right index and rejected the left index without re-enrollment.

KDE fingerprint unlock worked after all three suspend/resume cycles and
after reboot. The operator reported rejection on every wrong-finger attempt.
These checks are separate from the 60 trials above. They cover KDE screen
unlock, not SDDM login.

Post-reboot `fpcctl doctor` 0.2.0 passed: USB 10a5:9200 present,
fprintd 1.94.5-2.1 active, OpenCV 5.1.0-6.1 and direct dependencies present.
These checks establish functionality on this laptop, not authentication safety.
