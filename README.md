# Hatoriel — v1.0.2 Android Offline

Native assistant with a local-first architecture, Crimson Core avatar, seven configurable personality traits, four modes, approved memory, conversation history, voice features and reminders.

## Installation and builds

- Windows: download the **Hatoriel-Windows-Offline** artifact, extract its complete ZIP and run hatori_ai.exe. It includes llama.cpp CPU x64 and Qwen2.5-0.5B-Instruct GGUF; no Ollama or separate model download. Lite EXE/installer/portable artifacts require separately supplied runtime and model. Legacy Ollama-specific integrations remain optional only.
- Android: ARM64 debug APK includes llama.cpp JNI and a starter GGUF. Local mode is default, optional remote mode requires explicit consent. First query copies the bundled model into private storage; import replaces the selected model, not the bundled fallback. Physical-device testing pending.
- iOS: simulator and unsigned device app archives. Device installation requires signing; no App Store release. Local runtime support depends on compatible model/device.
- Open the Actions run for the desired platform; download the named artifact after the run succeeds.

## Data and privacy

Windows saves data in %LOCALAPPDATA%/HATORI_AI/memory.sqlite3 (portable: data/). The desktop database is not encrypted at rest. Close the application and copy the entire data folder before updating. Mobile memory transfer uses an explicit encrypted package; it is not automatic history sync. Remote model endpoints receive chat context according to the app's settings. Do not confuse loopback transport with a guarantee that a configured model service never contacts external servers.

## Release scope

Personality, adaptive communication, memory and proactive features from v0.8.x are retained. See [USER_GUIDE_UA.md](USER_GUIDE_UA.md), [CHANGELOG.md](CHANGELOG.md), [RELEASE_100.md](RELEASE_100.md) and [RELEASE_GATES.md](RELEASE_GATES.md). The v1.0.0 source milestone does not itself certify production readiness or publish a GitHub Release. Build success is not evidence of physical-device runtime behavior or model response quality.

## Build from source

Windows: Rust stable MSVC and Visual Studio Build Tools (C++); use BUILD_WINDOWS.bat or cargo build --release. Android and iOS use their existing CI workflows. First build requires dependencies. See earlier version notes in the repository for detailed feature history.
