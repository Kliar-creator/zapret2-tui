# Installation guide

[English](INSTALL.md) | [Русский](INSTALL.ru.md)

This guide walks through installing **zapret2-tui** and zapret2 on a Linux system
with systemd. The short version is in the [README](README.en.md).

## Requirements

| Component | Why | Notes |
|---|---|---|
| Linux + systemd | service management | `systemctl` is used for the `zapret2` unit |
| Rust 1.75+ and Cargo | build `zapret2-tui` | easiest via [rustup](https://rustup.rs) |
| `git`, `make`, `gcc` | install/build zapret2 | only if zapret2 is not installed yet |
| `nftables` (or `iptables`) | firewall backend for zapret2 | `nftables` is preferred |
| `ipset`, `libnetfilter_queue` | zapret2 dependencies | headers are needed to build zapret2 |
| `curl` | Tests tab, rustup | |
| `nslookup` or `host` | `blockcheck2.sh` | package `bind` / `dnsutils` / `bind-utils` |
| NetworkManager (`nmcli`) | "Apply DNS" action | optional, only for changing DNS from the TUI |
| `systemd-journal` group or root | read logs without `sudo` | `sudo zapret2-tui` always works |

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
`sudo pacman -U zapret2-tui-0.1.1-1-x86_64.pkg.tar.zst`. Remove the package with
`sudo pacman -Rns zapret2-tui`.

The same package is prepared for the AUR. AUR registration is temporarily
closed; once the AUR package is published, install it with
`yay -S zapret2-tui`.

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
sudo apt install ./zapret2-tui_0.1.1-1_amd64.deb
```

To build the `.deb` yourself on Debian/Ubuntu:

```bash
./packaging/debian/build-deb.sh
```

### From source (system-wide, recommended)

```bash
git clone https://github.com/Kliar-creator/zapret2-tui.git
cd zapret2-tui
./install.sh
```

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
   - install `libnetfilter_queue` with `pacman` on Arch if it is missing;
   - clone `https://github.com/bol-van/zapret2` into `/opt/zapret2`;
   - build it with `make systemd`;
   - set `NFQWS2_ENABLE=1` and `FWTYPE=nftables` (or `iptables` when `nft` is
     not available);
   - run `install_easy.sh`, enable the systemd unit and start the service.

On Debian/Ubuntu and Fedora install the dependencies from step 1 manually
before starting the installation from the TUI.

If `/opt/zapret2` already exists but is not a Git repository, the installer
stops and asks you to move or remove that directory first.

To verify the service after installation:

```bash
systemctl is-active zapret2
journalctl -u zapret2 -n 20 --no-pager
```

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

## Troubleshooting installation

| Problem | Solution |
|---|---|
| `cargo: command not found` | Install Rust with rustup and open a new shell or run `source "$HOME/.cargo/env"` |
| Rust version is too old | `rustup update stable`; distro Rust packages are often older than 1.75 |
| `sudo zapret2-tui: command not found` with a user-local install | Use `sudo "$(command -v zapret2-tui)"` or install system-wide with `./install.sh` |
| Permission denied on service/config | Run the TUI through `sudo`; it needs root to write `config` and manage systemd |
| `libnetfilter_queue` missing | Install `libnetfilter_queue` (Arch), `libnetfilter-queue-dev` (Debian) or `libnetfilter_queue-devel` (Fedora) |
| `/opt/zapret2 exists, but it is not a git repository` | Move or remove `/opt/zapret2` manually, then retry the install |
| `blockcheck2.sh` cannot find `nslookup` | Install `bind` (Arch), `dnsutils` (Debian) or `bind-utils` (Fedora) |
| Logs are empty without `sudo` | Add your user to `systemd-journal` and log in again |
