# Security Policy

## Supported Versions

| Version | Supported |
| :--- | :--- |
| `v1.0.0.000` (latest release) | Yes |
| Older builds | No |

## Reporting a Vulnerability

Please **do not** open public GitHub issues for security vulnerabilities (including `.dmod` WASM sandbox escapes, JNI bridge bugs, auth token handling, or OTA verification issues).

Report privately via:
- GitHub Private Vulnerability Reporting (Security tab), or
- Email: `Bludosdevsupport@gmail.com`

Include steps to reproduce, device/Android version, and affected component. We aim to acknowledge reports within 72 hours.

## Release Integrity

Official APKs are built and signed exclusively inside GitHub Actions using encrypted repository secrets (`KEYSTORE_BASE64`) and published with `SHA256SUMS.txt`. No signing keystores are stored in this repository.
