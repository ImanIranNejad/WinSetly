# WinSetly

**Windows deployment over your network.**

[فارسی](README.fa.md) · [Documentation](docs/en/getting-started.md) · [Roadmap](docs/en/roadmap.md)

WinSetly installs Windows 7, 10 and 11 on many machines at once from one
lightweight Linux server. A computer network-boots into a lean WinPE, the
operator walks a clean bilingual wizard — Windows version, disk and
partitions, user, apps — and WinSetly does the rest: partitioning, image
apply, driver injection, unattended setup, post-install apps and tweaks.
The same wizard also runs fully offline from a USB stick.

It exists because the classic free path is disappearing: Microsoft retired
the Deployment Toolkit and is deprecating Windows Deployment Services,
while the remaining tools are either heavy enterprise platforms, cloud
downloaders that need the internet, or disk cloners. WinSetly is the small,
fast, self-hosted middle: one server VM, one wizard, no cloud.


## Features

- **Network boot** via iPXE/wimboot (BIOS and UEFI), 1–10 simultaneous
  installs; **offline USB/ISO mode** with the same wizard.
- **Windows 7 / 10 / 11**, Pro and Ultimate, with optional bypass of
  Windows 11 hardware checks on older machines.
- **Manual partition mode from day one:** install onto an existing
  partition, see its top-level folders so the previous Windows partition
  is obvious, and every other partition is preserved untouched. Create,
  delete, format and resize are part of the plan.
- **Profiles** stored on the server (or on the USB export): Windows
  edition, layout, locale, hostname pattern with a configurable prefix,
  network settings, app selection and tweaks. Passwords are never stored
  in profiles.
- **App selection** like a checklist — Chrome, Firefox ESR, VLC, MPC-HC,
  Office 2024, WinRAR, VC++ Redistributables, DirectX and more — installed
  silently after setup. A failed app never stops the deployment; the final
  report lists what installed and what did not.
- **Clean Windows:** telemetry off, OneDrive kept out of startup, bloat
  removed, Windows Update on, BitLocker off by default.
- **Server Web UI:** live installation status per machine, profiles,
  categorized logs, images, drivers and settings. Dark by default with a
  light toggle; English and Persian (RTL) everywhere, in the wizard and
  the Web UI. Touch-friendly with an on-screen keyboard.
- **Dry run** mode to preview every step without touching the disk.
- **One-line server install** on Debian/Ubuntu, Fedora/RHEL, Arch and
  openSUSE, with a guided update from the same command or the Web UI.
- **Activation your way:** point Windows at your own licensed KMS host, a
  MAK key entered at install time, or an existing digital license.
  WinSetly ships no activation bypass.

## Architecture

```mermaid
flowchart LR
    subgraph LAN["Deployment LAN"]
        PC1["PC / laptop<br/>PXE boot"]
        PC2["PC / laptop<br/>PXE boot"]
        USB["Offline USB<br/>same wizard"]
    end
    subgraph Server["WinSetly server (Linux VM)"]
        DNS["dnsmasq<br/>DHCP + TFTP"]
        NGINX["nginx<br/>HTTP files"]
        CORE["winsetly-server<br/>API + Web UI"]
        STORE["images · drivers · apps<br/>profiles · logs"]
    end
    PC1 -->|iPXE + wimboot| DNS
    PC1 -->|boot.wim, images, apps| NGINX
    PC1 -->|register, progress, logs| CORE
    PC2 --> CORE
    USB -.->|optional| CORE
    CORE --> STORE
    NGINX --> STORE
```

The boot image stays lean — WinPE, the WinSetly agent and critical
network/storage drivers only. Windows images, driver packs and app
installers live on the server and are fetched over HTTP, so updating them
never means rebuilding boot media. Details:
[docs/en/architecture.md](docs/en/architecture.md).

## Status

Early foundation (0.1.0, unreleased). The domain core, server and Web UI
are in place and tested; the WinPE agent UI shell exists. Disk
enumeration, the deployment engine and boot-media building are the next
milestones — see the [roadmap](docs/en/roadmap.md) for exactly what works
and what does not yet. **Do not use on production machines yet; test on
virtual machines and spare disks.**

## Quick start (development)

```sh
git clone https://github.com/ImanIranNejad/WinSetly.git
cd winsetly
cargo run -p winsetly-server
# Web UI on http://localhost:8080 — a generated admin password is printed once.
```

Server installation on a Linux VM is covered in
[docs/en/getting-started.md](docs/en/getting-started.md).

## Repository layout

| Path | What |
| --- | --- |
| `crates/winsetly-core` | Pure domain logic: profiles, partition plans, unattend generation, state machine |
| `crates/winsetly-protocol` | Shared client/server wire types |
| `crates/winsetly-server` | Server binary + embedded Web UI |
| `crates/winsetly-agent` | WinPE installer UI (Slint, software renderer) |
| `server/` | One-line installer, systemd unit, dnsmasq/nginx/iPXE templates |
| `docs/en`, `docs/fa` | Documentation in English and Persian |

## License

WinSetly is **source-available**, not open source. Personal and internal
organizational use is free; modified versions must keep the WinSetly name
and credit; selling the software or rebranding it as your own is not
allowed; earning money from the software requires a paid commercial
license. See [LICENSE](LICENSE) for the full text.
