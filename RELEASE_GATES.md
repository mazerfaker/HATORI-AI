# Hatoriel release gates — v0.9.7

Baseline v0.9.6: Windows, Android, iOS CI succeeded. v0.9.7 integrates retry behavior, cancellation, bridge lifecycle, shared context and memory retrieval. No redesign or new model.

## Automated gates
- All platform CI workflows complete successfully for the same candidate commit.
- Shared context parity, cancellation after partial output, lexical/semantic fallback regression tests; synthetic performance test.
- Windows installer and portable package, Android debug ARM64 APK and unsigned iOS device/simulator outputs; SHA-256 artifacts.

## Manual gates before declaring production ready
- Windows clean install/upgrade/portable, chat persistence, failed/cancelled generation and retry, long context, voice/dictation and tray.
- Real local Ollama and llama-server models; measure CPU/RAM/latency, confirm Ukrainian/English answer quality.
- Android and iOS physical devices: connection, cancellation, memory consent, notifications, speech, transfer in both directions; verify revoked permissions.
- Computer actions: explicit confirmation, expiration, focus loss, cancellation, file scope and audit behavior; hostile filesystem and proxy testing remain outstanding.
- Release privacy review: dependency vulnerability review, local data retention, signing/distribution choices. No independent pentest performed; full storage encryption not implemented.

CI success is not a substitute for these manual tests. iOS unsigned builds are not App Store-ready; Android debug APK is not a production-signed release. Models and native runtime are separately installed.

## v0.9.8 RC1 additions
See RC1_QA.md. Baseline v0.9.7 passed all three CI workflows. RC1 packaging and migration checks passed. Physical device checks remain open.

## v0.9.9 RC2 additions
RC1 CI confirmed successful on all three platforms, including Windows package smoke. See RC2_QA.md. RC2 introduces exact previous installer upgrade smoke and mobile artifact metadata/integrity checks. RC2 CI and package checks passed on all platforms. Manual release gates remain open.

## v1.0.0 source milestone
Final candidate version 1.0.0; repeat RC2-to-1.0.0 installer upgrade smoke, package metadata, checksums and all platform regressions. The manual release-staging workflow requires successful runs from the exact candidate commit; it verifies downloaded payload hashes and does not publish a release. Final candidate CI, release staging and manual device gates pending. See RELEASE_100.md.
