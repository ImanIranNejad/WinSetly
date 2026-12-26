#!/usr/bin/env bash
# WinSetly server installer.
#
# One-line install (once releases are published):
#   curl -fsSL https://raw.githubusercontent.com/ImanIranNejad/WinSetly/main/server/install.sh | sudo bash
#
# Supports Debian/Ubuntu (apt), Fedora/RHEL (dnf), Arch (pacman) and
# openSUSE (zypper). Idempotent: running it again offers update/repair.
# What it sets up: winsetly user, /opt/winsetly, /var/lib/winsetly,
# /srv/winsetly/{boot,images,drivers,apps}, dnsmasq (DHCP/TFTP for iPXE),
# nginx (HTTP file service) and the winsetly systemd service.

set -euo pipefail

REPO="ImanIranNejad/WinSetly"
INSTALL_DIR="/opt/winsetly"
DATA_DIR="/var/lib/winsetly"
SERVE_DIR="/srv/winsetly"
CONFIG_DIR="/etc/winsetly"
SERVICE_USER="winsetly"

log() { printf '\033[1;33m==>\033[0m %s\n' "$*"; }
die() { printf 'error: %s\n' "$*" >&2; exit 1; }

require_root() {
    [ "$(id -u)" -eq 0 ] || die "run as root (sudo)"
}

detect_package_manager() {
    if command -v apt-get >/dev/null 2>&1; then echo apt
    elif command -v dnf >/dev/null 2>&1; then echo dnf
    elif command -v pacman >/dev/null 2>&1; then echo pacman
    elif command -v zypper >/dev/null 2>&1; then echo zypper
    else die "no supported package manager found (apt, dnf, pacman, zypper)"
    fi
}

install_packages() {
    local pm="$1"
    log "Installing prerequisites with $pm (dnsmasq, nginx, curl)"
    case "$pm" in
        apt)    apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq dnsmasq nginx curl ca-certificates ;;
        dnf)    dnf install -y -q dnsmasq nginx curl ca-certificates ;;
        pacman) pacman -Sy --noconfirm --needed dnsmasq nginx curl ca-certificates ;;
        zypper) zypper --non-interactive install dnsmasq nginx curl ca-certificates ;;
    esac
}

create_user_and_dirs() {
    if ! id "$SERVICE_USER" >/dev/null 2>&1; then
        log "Creating system user $SERVICE_USER"
        useradd --system --home-dir "$DATA_DIR" --shell /usr/sbin/nologin "$SERVICE_USER" \
            || useradd --system --home-dir "$DATA_DIR" --shell /sbin/nologin "$SERVICE_USER"
    fi
    mkdir -p "$INSTALL_DIR" "$DATA_DIR/profiles" "$CONFIG_DIR" \
        "$SERVE_DIR/boot" "$SERVE_DIR/images" "$SERVE_DIR/drivers" "$SERVE_DIR/apps"
    chown -R "$SERVICE_USER:$SERVICE_USER" "$DATA_DIR"
    chmod 750 "$CONFIG_DIR"
}

download_binary() {
    # TODO(release): publish winsetly-server binaries on GitHub Releases and
    # verify the checksum here. Until then, build from source:
    #   cargo build --release -p winsetly-server
    local arch url tmp
    arch="$(uname -m)"
    url="https://github.com/$REPO/releases/latest/download/winsetly-server-$arch"
    tmp="$(mktemp)"
    log "Downloading winsetly-server ($arch)"
    if curl -fsSL "$url" -o "$tmp"; then
        install -m 0755 "$tmp" "$INSTALL_DIR/winsetly-server"
        rm -f "$tmp"
    else
        rm -f "$tmp"
        die "download failed: $url (no release yet? build from source and copy the binary to $INSTALL_DIR/winsetly-server)"
    fi
}

install_configs() {
    local script_dir
    script_dir="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" && pwd)"
    log "Installing service and boot configuration"
    if [ -f "$script_dir/config/winsetly.service" ]; then
        install -m 0644 "$script_dir/config/winsetly.service" /etc/systemd/system/winsetly.service
        install -m 0644 "$script_dir/config/dnsmasq-winsetly.conf" /etc/dnsmasq.d/winsetly.conf
        install -m 0644 "$script_dir/config/boot.ipxe" "$SERVE_DIR/boot/boot.ipxe"
        # nginx layout differs per distro; drop the site where it is picked up.
        if [ -d /etc/nginx/sites-available ]; then
            install -m 0644 "$script_dir/config/nginx-winsetly.conf" /etc/nginx/sites-available/winsetly
            ln -sf /etc/nginx/sites-available/winsetly /etc/nginx/sites-enabled/winsetly
        else
            install -m 0644 "$script_dir/config/nginx-winsetly.conf" /etc/nginx/conf.d/winsetly.conf
        fi
    else
        log "Config templates not found next to install.sh; skipping (clone the repo for a full install)"
    fi
    if [ ! -f "$CONFIG_DIR/winsetly.env" ]; then
        # The server generates and prints a password on first start when
        # WINSETLY_ADMIN_PASSWORD is unset; set it here to choose your own.
        printf '# WINSETLY_ADMIN_USER=admin\n# WINSETLY_ADMIN_PASSWORD=change-me\n' \
            > "$CONFIG_DIR/winsetly.env"
        chmod 640 "$CONFIG_DIR/winsetly.env"
    fi
}

enable_services() {
    log "Enabling services"
    systemctl daemon-reload
    systemctl enable --now winsetly.service
    systemctl enable nginx >/dev/null 2>&1 || true
    systemctl restart nginx || true
    # dnsmasq is NOT started automatically: its DHCP range must match the
    # LAN first. Edit /etc/dnsmasq.d/winsetly.conf, then:
    #   systemctl enable --now dnsmasq
    log "dnsmasq config installed but not started; set your DHCP range in /etc/dnsmasq.d/winsetly.conf first"
}

do_install() {
    require_root
    local pm
    pm="$(detect_package_manager)"
    install_packages "$pm"
    create_user_and_dirs
    download_binary
    install_configs
    enable_services
    log "Done. Web UI: http://$(hostname -I 2>/dev/null | awk '{print $1}'):8080"
    log "Put Windows images in $SERVE_DIR/images and the WinPE boot.wim in $SERVE_DIR/boot"
}

do_update() {
    require_root
    create_user_and_dirs
    download_binary
    install_configs
    systemctl restart winsetly.service
    log "Updated."
}

do_status() {
    systemctl status winsetly.service --no-pager || true
    curl -fsS http://127.0.0.1:8080/api/health || true
    echo
}

main() {
    local action="${1:-}"
    if [ -z "$action" ]; then
        if [ -x "$INSTALL_DIR/winsetly-server" ]; then
            printf 'WinSetly is already installed.\n'
            printf '  1) Update\n  2) Status\n  3) Quit\n'
            read -r -p 'Choose: ' choice
            case "$choice" in
                1) action=update ;;
                2) action=status ;;
                *) exit 0 ;;
            esac
        else
            action=install
        fi
    fi
    case "$action" in
        install) do_install ;;
        update) do_update ;;
        status) do_status ;;
        *) die "usage: $0 [install|update|status]" ;;
    esac
}

main "$@"
