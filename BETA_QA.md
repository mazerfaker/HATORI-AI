# v0.9.0 Beta QA

Baseline v0.8.9 da020387: Windows, Android, iOS CI completed successfully. Beta adds bounded stream records (512 KiB), bounded embedding response (16 MiB), direct loopback/no redirects for model discovery and embeddings, empty response detection, request/history validation, worker panic recovery, safer config serialization and an idempotent chat index. No schema-destructive migration, no new UI redesign.

## Automated gate
- [ ] Windows cargo check and tests, release EXE, installer, portable
- [ ] Android shared Rust/JNI tests, JVM tests, lint, ARM64 debug APK
- [ ] iOS shared Rust/native tests, XCFramework, simulator and unsigned device builds

## Manual gate (not executed by CI)
- [ ] Windows clean install, upgrade with backup, portable restart and tray restore
- [ ] Android ARM64 device install, configured endpoint, cancel/retry, permissions
- [ ] iOS signed physical device, simulator launch, local model compatibility
- [ ] All platforms: Ukrainian/English chat, persona modes, approved memory, history persistence, deletion, malformed/empty responses, offline/unavailable backend, long input
- [ ] Voice/reticle, reminder snooze and DND, sync import/export and rejection
- [ ] Measure peak RAM/latency on representative devices; compare v0.8.9 and Beta (no measured savings claimed)
- [ ] Review actual generated replies for repetition and hallucinations

## Packaging
Existing CI artifact names are retained, with SHA-256 manifests added. Windows includes executable, installer and portable folder as separate artifacts. Android debug only, iOS unsigned device build; no signing keys or model weights included. Do not declare production readiness before device QA.
