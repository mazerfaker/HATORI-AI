# Hatoriel v0.9.8 — Release Candidate 1

Baseline: v0.9.7 passed Windows/Android/iOS CI for 9527068d. No new product features or design changes in RC1.

## Automated candidate checks
- On-disk legacy SQLite fixture with chat history, approved memory and partial config; open using production migration, reopen, check no duplicated messages, retained settings and SQLite integrity.
- Reject blank or missing chat rename.
- Windows runner installs the generated installer silently into an isolated temporary path, reinstalls the same version, compares installed EXE hash, uninstalls and verifies an unrelated marker survives. This is a packaging smoke test, not a GUI test or actual old-version executable upgrade.
- Generate explicit versioned Portable ZIP, unpack and compare EXE hash, verify portable flag and readme entries. Empty data directory may be recreated by the app. Models/runtime not bundled.
- SHA-256 checksum includes portable ZIP. Preserve previous CI artifact names and add explicit ZIP artifact.

## Still required
- Real previous-version installer upgrade, GUI startup, persistence on a user PC, uninstall with actual user data, real models and voice, mobile devices and production signing.
- Debug Android APK and unsigned iOS archives remain development distributions.
- Security limitations in SECURITY_REVIEW_096.md remain; no independent pentest or full disk encryption.
- Candidate CI confirmed successful: Windows 46287797627, Android 46287797631, iOS 46287797624. Windows RC1 package smoke test passed.
