# Architecture

WinSetly is deliberately small: a lean boot image, one server binary, and
the operating system's own boot services. Everything is modular so each
piece can be tested and replaced on its own.

## Principles

- **Lean WinPE, data outside.** `boot.wim` contains only WinPE, the
  WinSetly agent and critical network/storage drivers. Windows images,
  driver packs and app installers stay on the server (or the offline USB)
  and are fetched when needed. Updating content never rebuilds boot media.
- **One domain core.** Profiles, partition plans, hostname rules,
  `unattend.xml` generation and the deployment state machine live in
  `winsetly-core` as pure, unit-tested logic. The agent and the server
  share it, so validation can never drift between them.
- **Few dependencies, fast paths.** The server is a single Rust binary
  (axum + tokio) with the Web UI embedded; file transfer is nginx
  `sendfile` over plain HTTP on the LAN. The agent is a single static
  binary using Slint's software renderer — no GPU or runtime in WinPE.
- **Operator in control.** No zero-touch. The wizard shows every choice,
  including the folders inside existing partitions, before anything is
  erased. A dry run previews the whole plan.

## Components

| Component | Runs on | Responsibility |
| --- | --- | --- |
| `winsetly-agent` | Target PC, inside WinPE (or USB) | Wizard UI, disk/partition work, image apply, driver injection, progress reporting |
| `winsetly-server` | Linux server VM | Web UI, profile storage, live status, categorized logs |
| dnsmasq | Linux server VM | DHCP and TFTP for iPXE boot |
| nginx | Linux server VM | HTTP file service for boot files, images, drivers, apps |
| iPXE + wimboot | Target PC firmware | Network boot into WinPE (BIOS and UEFI) |

## Deployment flow

1. The PC PXE-boots; dnsmasq hands it iPXE, which loads the boot menu over
   HTTP. wimboot starts the lean WinPE.
2. The agent registers with the server and fetches the profile list.
3. The operator picks Windows, disk/partitions (automatic layout or an
   existing partition, others preserved), user and apps. The password is
   typed here and never leaves the machine.
4. The agent partitions, applies the image, injects drivers, writes the
   generated `unattend.xml`, and stages post-install apps and tweaks.
5. Progress and logs stream to the server; the Web UI shows every machine
   live. App/driver failures are collected and reported at the end instead
   of aborting the deployment.
6. Windows boots into OOBE, creates the account, runs first-logon tasks
   (tweaks, app installs, activation against the operator's own
   licensing) and lands on the desktop.

Offline mode replaces steps 1–2: the same agent and content ship on a USB
stick or ISO, and reporting to a server is optional.

## Data layout on the server

```
/opt/winsetly/winsetly-server     server binary
/var/lib/winsetly/profiles/       profile JSON files
/var/lib/winsetly/logs.jsonl      append-only log
/srv/winsetly/boot/               iPXE menu, wimboot, BCD, boot.sdi, boot.wim
/srv/winsetly/images/             install.wim / install.esd per Windows version
/srv/winsetly/drivers/            boot drivers and driver packs
/srv/winsetly/apps/               post-install app installers
/etc/winsetly/winsetly.env        admin account and bind settings
```

## Security boundaries

- Web UI: LAN-only, single admin account, generated password when unset.
- Passwords: install-time only, never in profiles, logs or API payloads.
- Activation: only the operator's own KMS host, MAK key or digital
  license. No bypass or emulation code, ever.
- USB/external disks are hidden in the wizard so they cannot be wiped by
  mistake.

## Themes

Four themes (Graphite Amber, Midnight Blue, Forest, Copper Plum), each
with dark and light palettes, live as shared design tokens in
`winsetly-core::theme`. The installer UI (Appearance button in the
header) and the server Web UI (Settings → Appearance & themes) read the
same tokens, apply changes instantly, and persist the choice locally.
Default: Graphite Amber, dark. The Web UI adds a System mode that
follows the browser/OS preference; WinPE has no reliable OS preference,
so the installer offers dark/light only.
