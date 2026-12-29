# Installation guide

[English](INSTALL.md) | [Русский](INSTALL.ru.md)

This guide walks through installing **zapret2-tui** and zapret2 on a Linux system
with systemd, OpenRC or runit. The init system is detected automatically. The
short version is in the [README](README.en.md).

## Requirements

| Component | Why | Notes |
|---|---|---|
| Linux + systemd, OpenRC or runit | service management | auto-detected: `systemctl`, `rc-service`/`rc-update` or `sv` |
| Rust 1.75+ and Cargo | build `zapret2-tui` | easiest via [rustup](https://rustup.rs) |
| `git`, `make`, `gcc` | install/build zapret2 | only if zapret2 is not installed yet |
| `nftables` (or `iptables`) | firewall backend for zapret2 | `nftables` is preferred |
| `ipset`, `libnetfilter_queue` | zapret2 dependencies | headers are needed to build zapret2 |
| `curl` | Tests tab, rustup | |
| `nslookup` or `host` | `blockcheck2.sh` | package `bind` / `dnsutils` / `bind-utils` / `net-dns/bind` |
| NetworkManager (`nmcli`) | "Apply DNS" action | optional, only for changing DNS from the TUI |
| logs access | read logs without `sudo` | `systemd-journal` group on systemd; read access to `/var/log/messages` or `/var/log/zapret2/current` on OpenRC/runit; `sudo zapret2-tui` always works |

Root privileges are required to control the service, write `/opt/zapret2/config`
and install zapret2.

## 1. Install system packages

Choose your distribution. If `rustc --version` is older than 1.75 or missing,
install Rust with rustup:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
```

Rust installed via rustup is available only to your user; the packages below can
be installed before or after it.

### Arch Linux

```bash
sudo pacman -S --needed git make gcc rust nftables ipset libnetfilter_queue \
    curl bind networkmanager
```

### Debian / Ubuntu

```bash
sudo apt update
sudo apt install -y git make gcc libc6-dev nftables ipset \
    libnetfilter-queue-dev curl dnsutils network-manager
```

Then install Rust via rustup as shown above — the `rustc` package in Debian
stable may be older than 1.75.

### Fedora

```bash
sudo dnf install -y git make gcc rust cargo nftables ipset \
    libnetfilter_queue-devel curl bind-utils NetworkManager
```

### Alpine Linux (OpenRC)

```bash
sudo apk add git make gcc musl-dev linux-headers rust cargo nftables ipset \
    libnetfilter_queue-dev libmnl-dev libnfnetlink-dev zlib-dev curl \
    bind-tools networkmanager
```

### Void Linux (runit)

```bash
sudo xbps-install -Sy git make gcc rust cargo nftables ipset \
    libnetfilter_queue-devel libmnl-devel libnfnetlink-devel zlib-devel \
    curl bind-utils NetworkManager
```

### Gentoo Linux (OpenRC by default)

```bash
sudo emerge --ask dev-vcs/git dev-build/make sys-devel/gcc dev-lang/rust \
    net-firewall/nftables net-firewall/ipset net-libs/libnetfilter_queue \
    net-misc/curl net-dns/bind net-misc/networkmanager
```

`dev-lang/rust-bin` can be used instead of `dev-lang/rust` to avoid compiling
the Rust toolchain. Gentoo uses OpenRC by default; systemd and runit profiles
are also detected automatically. `net-dns/bind` provides `nslookup` and `host`;
`net-misc/networkmanager` is optional (for the “Apply DNS” action). If you use
`iptables` instead of `nftables`, install `net-firewall/iptables` and
`net-firewall/ipset` as well. Portage is not automated by the TUI, so install
these packages before using **Install zapret2**.

Artix Linux with OpenRC or runit uses the Arch packages above (add your init
system packages instead of systemd if they are not already installed).

Check the toolchain:

```bash
rustc --version   # must be 1.75 or newer
cargo --version
```

## 2. Install zapret2-tui

### Arch Linux (pacman)

A signed binary repository is available at
https://kliar-creator.github.io/zapret2-tui:

```bash
curl -fsSL https://kliar-creator.github.io/zapret2-tui/arch/key.gpg -o /tmp/zapret2-tui-key.gpg
sudo pacman-key --add /tmp/zapret2-tui-key.gpg
sudo pacman-key --lsign-key 0E08B0F99C70E654CEC23D3B73B648FB98AC1FA3
printf '\n[zapret2-tui]\nSigLevel = Required DatabaseRequired\nServer = https://kliar-creator.github.io/zapret2-tui/arch/$arch\n' | sudo tee -a /etc/pacman.conf
sudo pacman -Syu zapret2-tui
```

Alternatively build the package locally:

```bash
git clone https://github.com/Kliar-creator/zapret2-tui.git
cd zapret2-tui/packaging/arch
makepkg -si
```

To build without installing, run `makepkg` and then
`sudo pacman -U zapret2-tui-0.1.4-1-x86_64.pkg.tar.zst`. Remove the package with
`sudo pacman -Rns zapret2-tui`.

The same package is prepared for the AUR; once the AUR package is published,
install it with `yay -S zapret2-tui`.

### Debian / Ubuntu (APT repository)

```bash
sudo install -d /usr/share/keyrings
curl -fsSL https://kliar-creator.github.io/zapret2-tui/key.gpg | sudo gpg --dearmor -o /usr/share/keyrings/zapret2-tui.gpg
echo "deb [arch=amd64 signed-by=/usr/share/keyrings/zapret2-tui.gpg] https://kliar-creator.github.io/zapret2-tui stable main" | sudo tee /etc/apt/sources.list.d/zapret2-tui.list
sudo apt update
sudo apt install zapret2-tui
```

Or install a single `.deb` from
[GitHub Releases](https://github.com/Kliar-creator/zapret2-tui/releases):

```bash
sudo apt install ./zapret2-tui_0.1.4-1_amd64.deb
```

To build the `.deb` yourself on Debian/Ubuntu:

```bash
./packaging/debian/build-deb.sh
```

### Void Linux (XBPS repository)

```bash
sudo tee /etc/xbps.d/zapret2-tui.conf >/dev/null <<'EOF'
repository=https://kliar-creator.github.io/zapret2-tui/xbps
EOF
sudo xbps-install -Sy zapret2-tui
```

On first use XBPS will ask to import the repository RSA key — confirm the
import (`Y`). Remove with `sudo xbps-remove zapret2-tui`. A standalone `.xbps`
is also attached to
[GitHub Releases](https://github.com/Kliar-creator/zapret2-tui/releases) and can
be installed from a local repository:

```bash
mkdir -p "$HOME/xbps-local"
xbps-rindex -a zapret2-tui-*.xbps
sudo xbps-install -R "$HOME/xbps-local" zapret2-tui
```

Build the `.xbps` yourself:

```bash
sudo xbps-install -Sy rust cargo xbps
./packaging/void/build-xbps.sh
```

For an `xbps-src` build use the template in `packaging/void/template`.

### From source (system-wide, recommended)

```bash
git clone https://github.com/Kliar-creator/zapret2-tui.git
cd zapret2-tui
./install.sh
```

On Gentoo this is the same command after emerging the packages from step 1.

`install.sh` builds the release binary with `--locked` and installs it to
`/usr/local/bin/zapret2-tui`. It uses `sudo` for the copy when it is not run as
root. To install to a different system prefix, run it as root, for example
`sudo PREFIX=/opt/zapret2-tui ./install.sh`.

Check the result:

```bash
zapret2-tui --version
```

### From source (user-local, without root)

```bash
git clone https://github.com/Kliar-creator/zapret2-tui.git
cd zapret2-tui
cargo build --release --locked
install -Dm755 target/release/zapret2-tui "$HOME/.local/bin/zapret2-tui"
```

Make sure `$HOME/.local/bin` is in your `PATH`. For the root mode, call the
binary by its full path because `sudo` normally resets `PATH`:

```bash
sudo "$(command -v zapret2-tui)"
```

## 4. Install zapret2

If zapret2 is already installed in `/opt/zapret2`, skip to the next step.

Start the TUI as root:

```bash
sudo zapret2-tui
```

1. Open **Overview** (tab `1`).
2. Select **Install zapret2** and press `Enter`, then confirm.
3. The TUI will:
   - check that `git`, `make` and `gcc` are available;
   - install `libnetfilter_queue` with `pacman`/`apk`/`xbps` if it is missing
     (on Gentoo emerge `net-libs/libnetfilter_queue` manually);
   - clone `https://github.com/bol-van/zapret2` into `/opt/zapret2`;
   - build it with `make systemd` on systemd, or `make all` on OpenRC/runit
     (so it does not link against `libsystemd`);
   - set `NFQWS2_ENABLE=1` and `FWTYPE=nftables` (or `iptables` when `nft` is
     not available);
   - run `install_easy.sh`, enable autostart and start/restart the service with
     the detected init system.

On Debian/Ubuntu, Fedora and Gentoo install the dependencies from step 1
manually before starting the installation from the TUI.

If `/opt/zapret2` already exists but is not a Git repository, the installer
stops and asks you to move or remove that directory first.

To verify the service after installation:

```bash
# systemd
systemctl is-active zapret2
journalctl -u zapret2 -n 20 --no-pager

# OpenRC
rc-service zapret2 status
rc-update show default | grep zapret2

# runit
sv status /var/service/zapret2      # /run/runit/service/zapret2 on Artix
```

### OpenRC and runit service details

On OpenRC the upstream `install_easy.sh` installs `/etc/init.d/zapret2`
(a symlink to `/opt/zapret2/init.d/openrc/zapret2`) and enables it with
`rc-update add zapret2`. The TUI checks autostart via `/etc/runlevels` and reads
logs from syslog (`/var/log/messages`, `/var/log/syslog`). On Alpine, install
`openrc` and use `rc-service zapret2 start` if you manage it from a shell. On
Gentoo (OpenRC), make sure a syslog daemon such as `app-admin/sysklogd` is
running if the Logs tab stays empty; the service commands are the same
`rc-service` / `rc-update` commands shown above.

On runit the TUI installs the service directory itself: `/etc/sv/zapret2` on
Void or `/etc/runit/sv/zapret2` on Artix, with `run`/`finish` scripts pointing
to `/opt/zapret2/init.d/sysv/zapret2`. Autostart is a link in the active
runsvdir (`/var/service` on Void, `/run/runit/service` on Artix) without a
`down` file; start/restart use `sv`. If `svlogd` is available, a `log/run`
service is added and logs are written to `/var/log/zapret2/current`.

Service state and autostart are independent, just like systemd and OpenRC:

- **Start service** runs `sv up` without enabling autostart: if the service is
  not linked yet, the link is created together with a `down` file so it will
  not start at boot;
- **Stop service** runs `sv down` and leaves autostart unchanged;
- **Enable autostart** removes the `down` file (creating the link if needed)
  without starting or stopping the service;
- **Disable autostart** creates the `down` file without stopping a running
  service; if the service is stopped, the link is removed from runsvdir.

## 5. First launch and strategy

Start the app with root privileges:

```bash
sudo zapret2-tui
```

1. Open **Strategy** (tab `2`).
2. Select **YouTube + Discord** and press `Enter`, then confirm.
   The app backs up the current `config`, writes `NFQWS2_OPT`, sets
   `MODE_FILTER=none` and `NFQWS2_ENABLE=1`, and restarts/starts the service.
3. Open **Tests** (tab `5`) and press `a` to check the built-in targets.
4. If YouTube pages load but video does not play, or another service fails,
   run `blockcheck2.sh` with `b` on the Strategy tab and adjust `NFQWS2_OPT`
   (press `e` to edit `config`).

The presets are starting points; DPI behaviour depends on the ISP and region.
See the [README](README.en.md#troubleshooting) for diagnostics.

## Updating

Update the TUI:

```bash
cd zapret2-tui
git pull --ff-only
./install.sh
```

Update zapret2 itself from **Overview → Update zapret2** inside `sudo zapret2-tui`.
The TUI runs `git fetch`/`git reset --hard origin/master`, rebuilds zapret2 and
restarts the service.

## Uninstalling

Remove the TUI:

```bash
sudo rm -f /usr/local/bin/zapret2-tui
rm -f "$HOME/.local/bin/zapret2-tui"
rm -rf "$HOME/.config/zapret2-tui"
```

zapret2 is removed with its own script:

```bash
sudo /opt/zapret2/uninstall_easy.sh
```

The upstream uninstaller knows about systemd and OpenRC, but not runit. On
runit also remove the service directory and link manually if they remain:

```bash
sudo rm -f /var/service/zapret2 /etc/runit/runsvdir/default/zapret2
sudo rm -rf /etc/sv/zapret2 /etc/runit/sv/zapret2
```

## Troubleshooting installation

| Problem | Solution |
|---|---|
| `cargo: command not found` | Install Rust with rustup and open a new shell or run `source "$HOME/.cargo/env"` |
| Rust version is too old | `rustup update stable`; distro Rust packages are often older than 1.75 |
| `sudo zapret2-tui: command not found` with a user-local install | Use `sudo "$(command -v zapret2-tui)"` or install system-wide with `./install.sh` |
| Permission denied on service/config | Run the TUI through `sudo`; it needs root to write `config` and manage the service |
| `libnetfilter_queue` missing | Install `libnetfilter_queue` (Arch), `libnetfilter-queue-dev` (Debian), `libnetfilter_queue-devel` (Fedora/Void/Artix) or `net-libs/libnetfilter_queue` (Gentoo) |
| `/opt/zapret2 exists, but it is not a git repository` | Move or remove `/opt/zapret2` manually, then retry the install |
| `blockcheck2.sh` cannot find `nslookup` | Install `bind` (Arch), `dnsutils` (Debian), `bind-utils` (Fedora/Void), `bind-tools` (Alpine) or `net-dns/bind` (Gentoo) |
| Logs are empty without `sudo` | On systemd add your user to `systemd-journal` and log in again; on OpenRC/runit allow reading `/var/log/messages` or `/var/log/zapret2/current` |
