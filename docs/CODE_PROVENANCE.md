# Code provenance

This document records the origin of code and third-party components used by Kordis.
It distinguishes upstream project code, local changes, vendored upstream source, and package dependencies. Kordis is the product name used by this repository; the original Litecord source project remains credited below and its MIT license notices are retained.

## Project code

| Area | Origin | Notes |
|---|---|---|
| Application baseline | [Ak4ai/Litecord](https://github.com/Ak4ai/Litecord) | The repository's `Cargo.toml` identifies this as the upstream project. Existing application code is maintained in this repository; changes made on this branch are local Kordis changes. |
| Rust application logic | This repository | New Rust code and edits are authored for Kordis unless a source is explicitly identified below. |
| UI definitions | This repository, using [Slint](https://slint.dev/) | The UI is written in Slint and connected to the Rust backend. Slint files are not a separate web application. |

## Vendored source

Two Slint crates are patched to local copies in `vendor/`:

| Local path | Upstream source | Version | Local reason |
|---|---|---:|---|
| `vendor/i-slint-core` | [slint-ui/slint](https://github.com/slint-ui/slint), crate `i-slint-core` | 1.17.1 | Local patch for a mouse-wheel scroll animation edge case; see `Cargo.toml` and `vendor/i-slint-core/animations/physics_simulation.rs`. |
| `vendor/i-slint-backend-winit` | [slint-ui/slint](https://github.com/slint-ui/slint), crate `i-slint-backend-winit` | 1.17.1 | Local patch preventing a hidden-window animation from continuously requesting redraws; see `Cargo.toml` and `vendor/i-slint-backend-winit/event_loop.rs`. |

These directories are modified upstream source, not code written from scratch. Their package metadata declares the Slint license expression:
`GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0`.
Review the upstream Slint licensing terms before redistributing binaries or source.

## Rust dependencies

Direct dependencies are declared in the root `Cargo.toml` and resolved versions are recorded in `Cargo.lock`.
Unless a dependency is patched under `[patch.crates-io]`, Cargo obtains its published crate source from the crates.io registry. The registry package metadata and each crate's own license file are authoritative for version-specific licensing.

Direct dependencies include:

- UI and windowing: `slint`, `i-slint-backend-winit`, `winit`, `tray-icon`
- Async and networking: `tokio`, `tokio-tungstenite`, `reqwest`, `futures-util`, `socket2`
- Serialization and data: `serde`, `serde_json`, `chrono`, `base64`
- Media and graphics: `image`, `jpeg-encoder`, `zune-jpeg`, `openh264`, `h264-reader`, `minimp3`, `lewton`, `mp4`, `symphonia-core`, `symphonia-codec-aac`
- Audio, cryptography and transport: `cpal`, `opus-rs`, `davey`, `aes-gcm`, `chacha20poly1305`, `rsa`, `sha2`, `x25519-dalek`, `nnnoiseless`, `str0m`
- Platform integration and utilities: `windows`, `windows-sys`, `windows-capture`, `gtk`, `x11rb`, `ashpd`, `libc`, `libloading`, `copypasta`, `mimalloc`, `cameras`, `rand`, `rayon`, `log`, `env_logger`, `qrcode`

This is a direct-dependency summary, not a complete transitive dependency inventory. Use `cargo tree` and `cargo metadata` against the checked-out lockfile for the complete resolved graph and package metadata.

## Changes authored in this branch

The following feature work is local to this repository and is not copied from an external implementation:

- Persistent accent-color presets integrated into the existing Slint theme.
- Local avatar override and reset, stored separately from the Discord account avatar.
- Inline embed poster thumbnails using the existing attachment preview path.
- Reaction model/UI integration and Gateway reaction event handling.
- Image viewer integration in the existing Kordis window.
- Attachment refresh batching and scroll-position preservation.

When a future change incorporates code from another repository, record the exact upstream URL, commit or release, file/path, license, and the local modifications here before merging it.

## Verification and maintenance

- Keep `Cargo.lock` committed so dependency resolution is reproducible.
- Check licenses for both direct and transitive dependencies before redistribution.
- Do not describe a third-party dependency as original Kordis code.
- Prefer small, traceable changes and retain upstream attribution and license notices in vendored source.
