# Hatoriel v1.0.0 — release preparation

Verified baseline: v0.9.9 commit 0ce23d3420c4f283ea0da573872977d4cbcd364e.
Windows CI 46288897199: passed including RC1-to-RC2 installer upgrade and package smoke.
Android CI 46288897162: passed including debug signature, metadata, archive and JNI verification.
iOS CI 46288897176: passed including bundle metadata, archives and checksums.
Nine RC2 artifacts were available and unexpired at review.

## Final source and build
Version 1.0.0 / mobile build 101. No new features or redesign. The final Windows job repeats upgrade smoke using the exact verified RC2 installer artifact, then runs reinstall/uninstall/portable checks. The prior artifact must remain accessible. Android/iOS preserve RC2 package checks.
Final CI is pending. Do not treat a version bump as evidence of a successful release build.

## Release staging
After all three v1.0.0 workflows succeed on the same commit, dispatch "Hatoriel 1.0.0 Release Staging" on that exact main commit with its SHA and three run IDs. This workflow does not compile again. It checks workflow identity, commit, repository, branch and conclusion, downloads the corresponding packages and QA hash lists, checks every selected payload against the original SHA-256 and validates ZIP/APK archive CRC. It creates an artifact containing versioned Windows EXE/installer/portable ZIP, Android debug APK, iOS simulator/unsigned/XCFramework archives, llama license, user documentation, build provenance and new SHA256SUMS.txt.
It does not create a tag or publish a GitHub Release. Review the staged artifact and manual gates before distribution. Staging may fail if previous artifacts expire. No signing credentials or production mobile signing are supplied.

## Open release gates
Real desktop GUI/model/voice tests, actual existing-user data upgrade, Android and iPhone physical-device testing, signing, dependency vulnerability review and independent penetration testing are not confirmed. Full local database encryption is not implemented. Windows packages are not newly code-signed; Android is debug-signed; iOS device archive is unsigned. Treat mobile packages as development distributions, not store-ready. No blanket claim of security or production readiness is made. See RELEASE_GATES.md and SECURITY_REVIEW_096.md.
