# Contributing to Kordis

Thanks for considering a contribution.

Kordis is an unofficial Discord desktop client built with Rust and Slint. The repository continues the MIT-licensed Litecord codebase; retain upstream notices and document any newly imported code in [docs/CODE_PROVENANCE.md](docs/CODE_PROVENANCE.md).

## Development target

The current primary target is Windows 10 x64. Linux and macOS changes are welcome, but platform-specific behavior must be validated on the relevant operating system before being described as supported.

## Set up

```bash
git clone https://github.com/Takusima/Kordis.git
cd Kordis
rustup update stable
rustup target add x86_64-pc-windows-msvc
```

Install Visual Studio 2022 Build Tools with the MSVC C++ build tools and Windows SDK.

## Before submitting

Run the checks relevant to your change:

```powershell
cargo fmt --check
cargo check --bin kordis
cargo test --bin kordis
cargo build --release --bin kordis
```

Keep commits focused. Do not combine unrelated refactors with bug fixes. Include the observed behavior, expected behavior, test command and test result in the pull request.

## Project conventions

- Follow the existing Rust and Slint patterns unless they are demonstrably causing a bug.
- Prefer small, reviewable changes over speculative abstractions.
- Preserve user data and backwards compatibility when changing configuration or storage paths.
- Do not claim performance improvements without repeatable measurements.
- Record third-party code origin, exact revision and license before copying it into the repository.
- Never commit tokens, credentials, personal logs or local account data.

## Pull requests

Open a pull request against the intended base branch. Explain the scope, risks, UI changes and platforms tested. A passing CI check is necessary but does not replace manual validation for audio, media, account storage or platform integration.
