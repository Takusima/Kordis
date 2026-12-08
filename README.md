# Kordis

**Kordis** is an unofficial desktop client for Discord, built with **Rust** and **Slint**.

This repository continues the MIT-licensed [Litecord](https://github.com/Ak4ai/Litecord) codebase. Kordis-specific changes and third-party code are documented in [Code Provenance](docs/CODE_PROVENANCE.md). Kordis is not affiliated with or endorsed by Discord.

[![CI](https://github.com/Takusima/Kordis/actions/workflows/ci.yml/badge.svg)](https://github.com/Takusima/Kordis/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/Rust-2021-orange)](https://www.rust-lang.org/)
[![Slint](https://img.shields.io/badge/UI-Slint-blue)](https://slint.dev/)
[![License](https://img.shields.io/badge/License-MIT-green)](LICENSE)

<p align="center">
  <img src="assets/demo_preview.gif" alt="Kordis interface preview" width="720">
</p>

## Project status

- **Version:** 1.4.0-beta
- **Primary target:** Windows 10 x64
- **Stage:** beta / active development
- **Prebuilt releases:** none published yet

Windows is the current development and validation target. Linux and macOS support should be treated as unvalidated until separate builds and tests are completed.

## Main features

- Text channels, direct messages and message attachments.
- Voice channels and audio communication.
- Screen sharing with hardware-encoding support where available. This area is still being validated across hardware and network configurations.
- Customizable appearance, including themes and local profile-picture settings.
- Local account-session storage with platform-specific protection.

Some features may be incomplete or behave differently depending on the Discord service, operating system, GPU, drivers and network configuration.

## Resource usage: initial observations

The figures below are preliminary user-reported observations, not controlled benchmark results.

| Metric | Kordis | Discord desktop |
| :--- | :--- | :--- |
| CPU while browsing chat | About **9%** typically; peaks of **up to 21%** observed | Not measured under the same conditions |
| RAM | About **112 MB** observed | Not measured under the same conditions |

The test machine, application versions, runtime, power profile and background workload have not yet been recorded. These values should not be used as a direct performance comparison. Repeatable measurements for both applications on the same machine are needed before making comparative claims.

Performance test scripts and usage notes are in [scripts/perf](scripts/perf/README.md).

## Build from source

### Requirements

- Windows 10 x64.
- Rust stable toolchain with the `x86_64-pc-windows-msvc` target.
- Visual Studio 2022 Build Tools with the C++ build tools (MSVC).

### Build

```powershell
git clone https://github.com/Takusima/Kordis.git
cd Kordis
cargo build --release --bin kordis
```

The executable is created at `target/release/kordis.exe`.

To run the application in development mode:

```powershell
cargo run --bin kordis
```

## Repository layout

| Path | Purpose |
| :--- | :--- |
| `src/` | Rust application logic |
| `ui/` | Slint interface definitions |
| `assets/` | Application icons and media |
| `docs/` | Technical notes, audits and provenance |
| `scripts/perf/` | Performance and end-to-end test scripts |

## Contributing

Keep changes focused and easy to review. Before submitting a change, run:

```powershell
cargo fmt --check
cargo check --bin kordis
cargo test --bin kordis
```

Describe what changed and which checks were run. Avoid unrelated refactoring in bug-fix commits.

## Credits and license

Kordis retains attribution to the original [Litecord project](https://github.com/Ak4ai/Litecord). The repository's MIT license is in [LICENSE](LICENSE). Vendored and third-party components may have separate license terms; see [Code Provenance](docs/CODE_PROVENANCE.md) before redistribution.
