# Roadmap

WinSetly is built gradually toward a professional, complete release. This
page states plainly what works today and what is still skeleton.

## Milestone 0 — Foundation (current)

Done and verified:

- [x] Rust workspace: `winsetly-core`, `winsetly-protocol`,
      `winsetly-server`, `winsetly-agent`
- [x] Core domain logic with unit tests: versioned profiles (no password
      field by design), GPT/MBR partition plans, manual plan that
      preserves other partitions, hostname generation, dynamic
      `unattend.xml`, deployment state machine, app catalog
- [x] Server: health, profile CRUD as JSON files, machine registration,
      progress reporting, categorized logs (in-memory + append-only file),
      admin auth with generated password
- [x] Web UI: graphite/amber, dark default + light toggle, EN/FA with RTL,
      live installations, profiles, logs with level filters
- [x] Agent UI (Slint): header with EN/FA and theme toggles, step rail,
      all wizard screens (Windows, Disk, User, Apps, Review with Dry Run,
      Progress) on sample data
- [x] Core: disk model with USB/external disks hidden, DiskPart script
      generation for auto and manual plans, deployment plan builder with
      Dry Run rendering and final report
- [x] Web UI Images/Drivers pages list files from the server data folders
- [x] Server installer skeleton: multi-distro detection, user/dirs,
      systemd unit, dnsmasq/nginx/iPXE templates, update menu
- [x] Bilingual docs, license, CI (fmt, clippy, test)

Skeleton / TODO in this milestone:

- [ ] Real disk enumeration and execution in WinPE (agent currently uses
      sample data behind the same model)
- [ ] Settings page in the Web UI (currently an explanatory panel)
- [ ] Release binaries so `install.sh` can download instead of building
      from source

## Milestone 1 — First install

- [x] WinPE boot media builder script (`tools/build-winpe.ps1`, ADK-based):
      lean `boot.wim` with agent and critical NIC/storage drivers, network
      boot payload, optional ISO/USB — not yet run on a Windows machine
- [x] Disk enumeration code for WinPE (USB/external disks hidden, partition
      list with top-level folders); compiles for the Windows target, not
      yet run on real hardware
- [x] Deployment execution code: DiskPart, DISM apply/inject, bcdboot,
      continue-on-error report — compiles for Windows, untested on hardware
- [ ] First real install: Windows 11 on Proxmox, then real hardware
- [ ] Dry run end to end on hardware

## Milestone 2 — Complete wizard

- [ ] All wizard steps, touch + on-screen keyboard, full EN/FA strings
- [ ] Manual partition editor: create, delete, format, resize
- [ ] Windows 10 and Windows 7 paths (BIOS + UEFI), driver packs
- [ ] Post-install apps and tweaks with final install report
- [ ] Profiles in the wizard; offline USB/ISO export

## Milestone 3 — Professional server

- [ ] Image and driver management in the Web UI
- [ ] Update check in the Web UI and guided update
- [ ] Log search/export, deployment history per machine
- [ ] One-line install from published releases on all supported distros

## Later

- [ ] Active Directory join option
- [ ] Secure Boot friendly boot chain
- [ ] More app catalog entries and custom app packages
