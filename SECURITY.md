# Security Policy & Privacy

Kordis is an unofficial desktop client for Discord. This repository continues the MIT-licensed Litecord codebase; code provenance is documented in [docs/CODE_PROVENANCE.md](docs/CODE_PROVENANCE.md).

## Supported versions

Kordis is currently in beta. Security fixes are developed on the active Kordis branch. No stable release is currently published.

## Account data and privacy

- On Windows, saved account sessions are stored under `%APPDATA%/Litecord/session.vault` and protected with Windows DPAPI. The legacy directory name is retained for compatibility with existing installations.
- On Linux, the vault uses the legacy `~/.config/litecord/session.vault` location and an application-derived AES-256-GCM key. This implementation is not a substitute for an OS keyring or hardware-backed secret storage.
- The application contacts Discord services for normal client functionality, GitHub for update checks, and the configured signaling service for screen-sharing setup.
- Network proxies can be configured by the user. Do not describe the application as making direct connections only.
- Treat local logs and diagnostic reports as potentially sensitive before sharing them.

These statements describe the current implementation and should not be read as a guarantee that every security property has undergone an independent audit.

## Reporting a vulnerability

Do not publish exploitable vulnerabilities or account tokens in public issues.

Report security problems privately through [GitHub Security Advisories for Kordis](https://github.com/Takusima/Kordis/security/advisories/new). Include the affected commit, operating system, reproduction steps and relevant logs with secrets removed.
