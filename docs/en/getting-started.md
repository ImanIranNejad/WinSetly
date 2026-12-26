# Getting Started

## Try the server (development)

Requirements: a stable Rust toolchain.

```sh
git clone https://github.com/ImanIranNejad/WinSetly.git
cd winsetly
cargo run -p winsetly-server
```

Open <http://localhost:8080>. If `WINSETLY_ADMIN_PASSWORD` is not set, the
server generates an admin password and prints it once in the terminal.
Configuration is via environment variables:

| Variable | Default | Meaning |
| --- | --- | --- |
| `WINSETLY_BIND` | `0.0.0.0:8080` | Listen address |
| `WINSETLY_DATA_DIR` | `./data` | Profiles and logs directory |
| `WINSETLY_ADMIN_USER` | `admin` | Web UI user |
| `WINSETLY_ADMIN_PASSWORD` | generated | Web UI password |

Run the tests with `cargo test` and lint with
`cargo clippy --all-targets -- -D warnings`.

## Install on a Linux server VM

Sizing that works: 2–4 GB RAM, 120 GB SSD, one gigabit (or faster) NIC.
Supported distributions: Debian/Ubuntu, Fedora/RHEL, Arch, openSUSE.

```sh
curl -fsSL https://raw.githubusercontent.com/ImanIranNejad/WinSetly/main/server/install.sh | sudo bash
```

The installer sets up the `winsetly` user, directories, the systemd
service, dnsmasq (DHCP/TFTP) and nginx (HTTP file service). It does not
start dnsmasq automatically: first set your LAN's DHCP range and interface
in `/etc/dnsmasq.d/winsetly.conf`, then `systemctl enable --now dnsmasq`.
Running the same command again offers update and status.

Until release binaries are published, build the server from source and
copy it into place:

```sh
cargo build --release -p winsetly-server
sudo install -m 0755 target/release/winsetly-server /opt/winsetly/winsetly-server
sudo systemctl restart winsetly
```

Then add content:

- Windows images (`install.wim`/`install.esd`) under `/srv/winsetly/images/`
- WinPE boot files (`wimboot`, `BCD`, `boot.sdi`, `boot.wim`) under
  `/srv/winsetly/boot/` (boot media builder: milestone 1)
- Driver packs under `/srv/winsetly/drivers/`, app installers under
  `/srv/winsetly/apps/`

## Build the WinPE agent

The agent targets Windows and is excluded from the default workspace build
so server development stays fast:

```sh
rustup target add x86_64-pc-windows-msvc
cargo build -p winsetly-agent --release --target x86_64-pc-windows-msvc
```

It uses Slint's software renderer, so it runs in WinPE without a GPU or
any installed runtime.

## Safety

Deployment erases disks. Test on virtual machines and spare disks first,
keep backups, and use dry run to preview a plan before applying it.
