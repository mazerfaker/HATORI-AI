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

## v0.9.1 stability
Baseline v0.9.0 52d5c16e: all three CI runs successful and artifacts published. Desktop: 3-second SQLite busy timeout, specific initialization failures, persistent session warning on failed message/settings writes, invalid config retained without automatic overwrite, text-only retry of the last unanswered user message without duplication. Attachment retries retain their existing separate behavior. New chat writes reject orphan/empty/invalid-role entries; stale memory updates reject deleted IDs; numeric importance clamped on read. Mobile empty replies rejected before persistence. Existing history and settings schema retained. Tests for orphan prevention, blank messages, stale updates and corrupted importance; physical-device and fault-injection tests remain pending. Session-only text is not guaranteed to survive restart; no database repair or backup automation.

## v0.9.2 performance
Windows: default visible history window 100 entries, expandable in 100-entry pages; full search and disk history retained. This limits rendering, not full SQLite loading. Idle repaint 250 ms, minimized idle 500 ms, optional economy mode 66 ms active and 500 ms idle. Reticle visual design unchanged. Stream batching sends first text immediately, then on arrival at >=25 ms or >=1024 bytes; flushes on successful completion, discards failed partial output as before. Diagnostics display elapsed time, first UI text latency, UI batches and bytes (not token counts). No whole-config clone on generation. Shared core skips empty chunks, avoids cloning oversized messages before truncation, and restricts temporary memory-match sets to query terms. Synthetic stream test verifies identical Unicode output and fewer than 1000 UI events for 10000 fragments; not an actual model benchmark. CPU/RAM/FPS measurements on devices still pending. No model quantization or GPU changes.

## v0.9.3 UX polish
Windows: scrollable sidebar and collapsible appearance/preferences, localized common controls, clear chat search, composer placeholder and Unicode character count, disabled empty/oversized send, keyboard hints, per-message copy, first-run instructions. Android/iOS: composer character counts and disabled oversized/empty sends. Stop remains available during generation. Existing layout, palette, avatar and data schema preserved. Mobile UI remains primarily Ukrainian; full app-wide localization and real-device layout/keyboard testing pending. Baseline v0.9.2 CI and synthetic performance step successful. Manual QA: narrow/short windows, sidebar scroll, Shift+Enter, Unicode count, copy, search clear, setup, Android and iOS input/stop states.

## v0.9.4 cross-platform refinement
Baseline v0.9.3: all three CI runs passed. Android/iOS response limits now both use 256 KiB UTF-8 output and 512 KiB per NDJSON record; invalid UTF-8 rejected on Android. Both validate model names up to 256 bytes. Sync plans exclude transient mood; Android Unicode whitespace and category validation, Windows corrupt-settings import guard. Added shared Rust and Android decoder tests. No changes to TLS/endpoint rules, signing, voice engines or physical-device compatibility; cross-device transfer, live connection and voice testing still require devices. No automatic sync.

## v0.9.5 advanced intelligence
Baseline v0.9.4: all three CI runs successful. Shared deterministic intent classification (UA/EN/RU), expanded exact continuation phrases, bare corrections inherit user context, acknowledgments do not trigger memory retrieval and are skipped on later continuations. Explicit leading memory opt-out suppresses approved memory records for that turn and inherited follow-ups; existing profile/history remain separate. Generic task words excluded from lexical memory matching. Desktop semantic matches supplement lexical hits rather than displace them. Shared prompt guidance on constraints, evidence and ordered steps; no model training, automatic actions or new backend. Tests cover classification, Unicode, memory filtering and mobile opt-out. Actual response quality, hallucination rate, model-specific capability and latency have not been measured. No claim of autonomous task planning or fact verification.

## v0.9.6 security review
See SECURITY_REVIEW_096.md for changes and residual risks. Added authorization/header/role, permission revocation, document isolation, encryption envelope regressions; Android persistence guards; SQLite secure_delete for future deletes. No new full-storage encryption or independent audit. CI pending.

## v0.9.7 final integration
Baseline v0.9.6 all CI passed. Desktop retry does not repeat emotion observation or memory suggestions. Late queued successful generation is discarded after user cancellation; attachment draft restored. Clear stale bridge secret after worker exits. Shared core checks cancellation before backend and skips embedding lookup when lexical memory already fills all 12 slots. Mobile clamps profile before mood/style planning. Added cross-platform prompt parity and cancellation regression tests, separate Windows integration test step and release gates artifact. Physical-device, speech, model quality and independent security testing remain pending; see RELEASE_GATES.md.

## v0.9.8 RC1
Feature freeze. See RC1_QA.md. Added legacy on-disk SQLite migration regression, chat rename validation, Windows package smoke and portable ZIP checksum. CI pending.

## v0.9.9 RC2
RC1 passed all CI and Windows package smoke. RC2 adds previous installer upgrade, mobile package checks and explicit missing chat errors. See RC2_QA.md. CI pending; no manual runtime testing claimed.

## v1.0.0 source milestone
RC2 confirmed passed all platform workflows, including package checks. Final candidate retains existing functionality; adds RC2 installer upgrade smoke, final documentation and explicit staging gate. Final CI/staging and physical-device/manual gates remain pending. See RELEASE_100.md.
