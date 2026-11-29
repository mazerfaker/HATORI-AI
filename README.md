# Hatoriel — v0.9.9 Release Candidate 2

Native assistant with a local-first architecture, Crimson Core avatar, seven configurable personality traits, four modes, approved memory, conversation history, voice features and reminders.

## Installation and builds

- Windows: GitHub Actions provides an EXE, Inno Setup installer and portable package. Install and start Ollama, then pull a compatible local model (e.g. `ollama pull qwen2.5:3b`), or configure a compatible local llama-server and GGUF model. Model weights and external runtimes are not bundled.
- Android: ARM64 debug APK, configured compatible server required for chat; GGUF import alone is not local inference.
- iOS: simulator and unsigned device app archives. Device installation requires signing; no App Store release. Local runtime support depends on compatible model/device.
- Open the Actions run for the desired platform; download the named artifact after the run succeeds.

## Data and privacy

Windows saves data in %LOCALAPPDATA%/HATORI_AI/memory.sqlite3 (portable: data/). The desktop database is not encrypted at rest. Close the application and copy the entire data folder before updating. Mobile memory transfer uses an explicit encrypted package; it is not automatic history sync. Remote model endpoints receive chat context according to the app's settings. Do not confuse loopback transport with a guarantee that a configured model service never contacts external servers.

## Release candidate scope

Personality, adaptive communication, memory and proactive features from v0.8.x are retained. See RELEASE_GATES.md, RC1_QA.md and RC2_QA.md for verification gates and platform limitations. Build success is not evidence of physical-device runtime behavior or model response quality.

## Build from source

Windows: Rust stable MSVC and Visual Studio Build Tools (C++); use BUILD_WINDOWS.bat or cargo build --release. Android and iOS use their existing CI workflows. First build requires dependencies. See earlier version notes in the repository for detailed feature history.
