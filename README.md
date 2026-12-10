# Kordis

**Kordis** is an unofficial desktop client for Discord, built with **Rust** and **Slint**.

This repository continues the MIT-licensed [Litecord](https://github.com/Ak4ai/Litecord) codebase. Kordis-specific changes and third-party source are tracked in [Code Provenance](docs/CODE_PROVENANCE.md). Kordis is not affiliated with or endorsed by Discord.

[![CI](https://github.com/Takusima/Kordis/actions/workflows/ci.yml/badge.svg)](https://github.com/Takusima/Kordis/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/Rust-2021-orange)](https://www.rust-lang.org/)
[![Slint](https://img.shields.io/badge/UI-Slint-blue)](https://slint.dev/)
[![License](https://img.shields.io/badge/License-MIT-yellow)](LICENSE)

<p align="center">
  <img src="assets/demo_preview.gif" alt="Kordis interface preview" width="720">
</p>

## Project status

- **Version:** `0.1.0-beta`
- **Primary development and validation target:** Windows 10 x64
- **Stage:** beta / active development
- **Published Kordis releases:** none at the time of this revision

The current CI and release workflows target Windows 10 x64. Linux and macOS-related code remains in the repository, but those platforms are not part of the current CI/release matrix and should be treated as unvalidated.

The Kordis rebrand is present in this development branch. Some internal data paths and asset filenames still retain Litecord naming; those are being handled separately to avoid breaking existing user data.

## Main features

The repository currently contains the following application areas:

- **Chat:** text channels, direct and group messages, message history, replies, embeds, reactions and message spoiler formatting.
- **Attachments and media:** image previews and an in-app image viewer, embed poster thumbnails, file uploads, spoiler attachments, and supported audio/video playback.
- **Emoji and stickers:** picker UI and cached custom emoji assets.
- **Voice:** audio communication built around CPAL and Opus, with DAVE protocol integration in the voice subsystem.
- **Screen sharing:** screen capture, video encoding/decoding paths and Discord Go Live integration. Hardware acceleration depends on the operating system, GPU, drivers and selected backend.
- **Appearance:** light/dark themes, accent presets and a local avatar override. The local avatar override does not change the Discord account profile.
- **Account sessions:** local storage for account sessions with platform-specific protection.

This list describes code present in the repository; it does not mean every feature has been validated on every supported device or Discord account. Behavior may change with Discord service updates, hardware and driver support, and network conditions.

## Performance status

Performance is a development priority, but **there are not yet comparable, repeatable CPU and RAM measurements for Discord, Litecord and Kordis under one shared test setup**. No performance advantage is claimed here.

### CPU

| Scenario | Official Discord | Litecord | Kordis |
| :--- | :---: | :---: | :---: |
| Idle | Not measured | Not measured | Not measured |
| Open chat | Not measured | Not measured | Not measured |
| Chat scrolling | Not measured | Not measured | Not measured |
| Long conversation | Not measured | Not measured | Not measured |
| Active chat with media | Not measured | Not measured | Not measured |

### RAM

| Scenario | Official Discord | Litecord | Kordis |
| :--- | :---: | :---: | :---: |
| Idle | Not measured | Not measured | Not measured |
| Open chat | Not measured | Not measured | Not measured |
| Chat scrolling | Not measured | Not measured | Not measured |
| Long conversation | Not measured | Not measured | Not measured |
| Active chat with media | Not measured | Not measured | Not measured |

Values will be added only after repeated measurements on the same machine, OS, display settings, test account and message history. GPU usage, startup time, UI frame rate and binary size also remain to be measured. Figures from the upstream Litecord README and informal observations are not substituted for this comparison.

The existing [performance scripts](scripts/perf/README.md) are Windows-oriented and focus mainly on idle wakeups, voice and screen-sharing tests. They use a test-only automation build and do not yet provide the required three-client chat-scrolling benchmark. **Do not distribute builds made with the `automation` feature enabled.**

## Platform status

| Platform | Current status |
| :--- | :--- |
| Windows 10 x64 | Primary development target. CI runs `cargo check` and `cargo test`; the release workflow builds an installer and a portable ZIP. |
| Linux | Source and platform-specific code are present, but the current Kordis CI and release workflows do not validate or package Linux. |
| macOS | Some platform-specific code is present, but the current Kordis CI and release workflows do not validate or package macOS. |

A successful Windows CI run is not proof of runtime correctness for every audio device, GPU, screen-capture backend or Discord feature.

## Build from source

### Requirements

- Windows 10 x64.
- Rust stable toolchain.
- Target `x86_64-pc-windows-msvc`.
- Visual Studio 2022 Build Tools with the MSVC C++ build tools and Windows SDK.

### Commands

Clone the repository and build the main application:

```powershell
git clone https://github.com/Takusima/Kordis.git
cd Kordis
rustup target add x86_64-pc-windows-msvc
cargo build --release --bin kordis
```

The executable is created at `target/release/kordis.exe`.

Run the application in development mode:

```powershell
cargo run --bin kordis
```

Run the checks used by the current Windows CI:

```powershell
cargo fmt --all -- --check
cargo check --bin kordis
cargo test --bin kordis
```

For the exact system dependencies and packaging steps, refer to the current [CI workflow](.github/workflows/ci.yml) and [Windows release workflow](.github/workflows/build.yml).

## Repository layout

| Path | Purpose |
| :--- | :--- |
| `src/` | Rust application logic: authentication, Gateway, chat, voice, media and utilities |
| `ui/` | Slint interface and UI components |
| `assets/` | Icons, interface assets, demos and fonts |
| `docs/CODE_PROVENANCE.md` | Upstream attribution, local changes and vendored source |
| `scripts/perf/` | Performance and end-to-end test scripts |
| `.github/workflows/` | CI and Windows release automation |

## Security and privacy

The repository contains local account-session storage and platform-specific cryptographic code. This description is not a security certification or a claim that every platform implementation has passed an independent audit.

See [SECURITY.md](SECURITY.md) for the project's security reporting policy and [Code Provenance](docs/CODE_PROVENANCE.md) for notes about upstream and third-party code.

## Credits and licensing

Kordis continues the [Litecord](https://github.com/Ak4ai/Litecord) codebase. The root [LICENSE](LICENSE) retains the upstream MIT copyright and permission notice.

The root MIT license does **not** replace the license terms of vendored or third-party components. In particular, the provenance document identifies locally vendored Slint source with its own license expression, and the bundled Inter font includes its SIL Open Font License 1.1 notice at `assets/fonts/OFL.txt`. Review the relevant notices and dependency licenses before redistributing source or binaries.

Kordis is an unofficial third-party client. Discord is a trademark of Discord Inc.; this project is not sponsored, supported or endorsed by Discord.
