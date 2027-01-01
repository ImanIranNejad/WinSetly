# Changelog

All notable changes to WinSetly are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions
follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Appearance & themes: four themes (Graphite Amber, Midnight Blue,
  Forest, Copper Plum), each in dark and light mode, shared as design
  tokens from `winsetly-core::theme` between the installer UI and the
  server Web UI. Instant apply, persisted locally, contrast-tested.
  Default remains Graphite Amber in dark mode. The Web UI also offers
  a System mode; the WinPE installer offers dark/light only, since
  WinPE has no reliable OS preference.

- Project foundation: Rust workspace with `winsetly-core` (profiles,
  partition plans, hostname generation, unattend.xml generation,
  deployment state machine, app catalog), `winsetly-protocol` (shared
  client/server types), `winsetly-server` (profile storage, live
  installation tracking, categorized logs, Web UI) and `winsetly-agent`
  (Slint installer UI skeleton for WinPE).
- Server install script with multi-distro support, systemd unit, and
  dnsmasq/nginx/iPXE configuration templates.
- Bilingual documentation (English and Persian).
- Disk model, DiskPart script generation and a deployment plan builder
  with Dry Run rendering in `winsetly-core`.
- Complete agent wizard screens (Windows, User, Apps, Review, Progress).
- Server file listing API and Web UI Images/Drivers pages.
- WinPE boot media builder script and Windows platform layer in the agent
  (disk enumeration, DiskPart/DISM execution), checked for the Windows
  target.
