# Hatoriel — changelog

## 1.0.2 — Android Offline
- Native ARM64 JNI inference using the existing llama.cpp C++ core, bundled verified GGUF, explicit optional remote mode, import and resource profiles.
- Cancellation and streamed UTF-8 output; APK integrity checks. Physical-device runtime QA pending.

## 1.0.1 — Offline First
- Default to managed llama.cpp and GGUF, migrate legacy backend choice once, auto-start when files exist and poll readiness.
- Offline CPU x64 ZIP with verified upstream runtime and starter model; real inference smoke in Windows CI. Lite packages remain available.
- Clear local errors and runtime log; no Ollama dependency for native text chat. Legacy image/bridge/embedding features still require their existing backend if explicitly selected.

## 1.0.0
- Final version alignment across Rust, Windows installer, Android and iOS.
- Preserve RC2 functionality and Crimson Core design; no new features.
- Repeat upgrade smoke from the verified RC2 installer to 1.0.0.
- User guide, release notes, and manual staging of validated platform artifacts.
- The build and staging results are pending; see RELEASE_100.md for limitations.

## 0.9.9 — RC2
- Exact RC1 installer upgrade smoke, package identity and integrity checks on Android/iOS.
- Missing chat errors and visible storage read warnings.

## 0.9.8 — RC1
- Feature freeze, legacy SQLite migration regression, installation/reinstall/uninstall smoke, portable ZIP and checksums.

## 0.9.7 — Final Integration
- Retry/cancellation fixes, bridge lifecycle cleanup, context parity and memory regression tests.

## 0.9.6 — Security & Privacy
- Bridge authorization and role validation, no-store headers, key cleanup, secure_delete for future SQLite deletion, mobile persistence safeguards, permission and encryption tests.

## 0.9.5 — Advanced Intelligence
- Shared intent rules in UA/EN/RU, continuation and correction handling, more selective memory retrieval and opt-out.

## 0.9.4 — Cross-Platform Refinement
- Encrypted manual sync validation and consistent mobile transport limits.

## 0.9.3 — User Experience Polish
- Localized common desktop controls, search, composer and copy; mobile length validation.

## 0.9.2 — Performance Optimization
- Bounded stream batches, paged chat rendering and economy repaint policy.

## 0.9.1 — Beta Stability
- Storage failure reporting, retry without duplicate user message, validation.

## 0.9.0 — Personal AI Companion Beta
- Bounded inference streams, response validation and platform QA packages.

## 0.8.4–0.8.9
- Long-term memory continuity, approved memory drafts and chat search, deeper context, natural communication, opt-in proactive reminders/check-ins, and personality refinement.

Earlier feature history is in the repository version notes and commits.
