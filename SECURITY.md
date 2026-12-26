# Security Policy

## Reporting a vulnerability

Please report security issues privately through GitHub Security Advisories
on this repository instead of opening a public issue. Include the version,
your setup (server OS, network layout) and steps to reproduce.

## Security model

- The Web UI is for the internal LAN only. Do not expose it to the
  internet. It is protected by a single admin account; when
  `WINSETLY_ADMIN_PASSWORD` is not set, the server generates a password and
  prints it once at startup, so the UI is never open by default.
- Install passwords are entered in the wizard at install time. They are
  never stored in profiles, never sent to the server and never logged.
- Machines report progress to the server over the LAN without credentials;
  those payloads contain no secrets. Treat the deployment LAN as trusted,
  as with any PXE environment: anyone on it can network-boot.
- WinSetly ships no Windows images, drivers or activation tooling.
  Activation is configured only against licensing the operator owns
  (their KMS host, a MAK key entered at install time, or a digital
  license).

## Supported versions

Only the latest release receives security fixes while the project is in
its 0.x phase.
