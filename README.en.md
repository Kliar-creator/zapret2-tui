# zapret2-tui

[English](README.en.md) | [Русский](README.md) | [Installation guide](INSTALL.md)

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![CI](https://github.com/Kliar-creator/zapret2-tui/actions/workflows/ci.yml/badge.svg)](https://github.com/Kliar-creator/zapret2-tui/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org/)

**`zapret2-tui`** is a terminal UI for managing [zapret2](https://github.com/bol-van/zapret2)
(`nfqws2`) on Linux. It brings the service, DPI-bypass strategies, hostlists,
logs and connectivity checks into one window.

The app is written in Rust (ratatui + crossterm) and compiles to a single
binary. It does not implement DPI bypass itself — it manages an existing
zapret2 installation in `/opt/zapret2` and the `zapret2` service (systemd,
OpenRC or runit — detected automatically).

```
┌ Overview ──────────────────────────────────┐┌ Actions ──────────────────────┐
│ ✔ Installed: /opt/zapret2                  ││ ▸ ▶  Start service             │
│ Service:        ● active · uptime 12m 4s   ││   ■  Stop service              │
│ Autostart:      ✔ enabled                  ││   ⟳  Restart                   │
│ nfqws2 PID:     1234                       ││   ⏻  Disable autostart         │
│ FWTYPE:         nftables  MODE_FILTER: …   ││   ⬇  Update zapret2            │
│ NFQWS2_ENABLE:  1 (enabled)   rules: 5     ││   ✎  Edit config               │
└────────────────────────────────────────────┘│   ⚙  Strategy picker           │
                                              └────────────────────────────────┘
```

## Screenshots

![Overview tab](docs/screenshots/overview.png)

*Overview: service status, actions and task output.*

![Tests tab](docs/screenshots/tests.png)

*Tests: connectivity checks for Discord, YouTube, Google, Cloudflare and Twitch.*

## Features

### Overview
- installation status, zapret2 commit, service state/uptime and `nfqws2` PIDs;
- start / stop / restart the service and toggle autostart;
- install or update zapret2 from Git (clone, build, `install_easy.sh`);
- live progress output inside the TUI;
- open `config` in `$EDITOR`.

### Strategy
- ready-to-use `NFQWS2_OPT` presets:
  - **YouTube + Discord** — YouTube TLS fake + multidisorder and QUIC fake,
    a separate gentle TLS profile for Discord, plus a voice profile
    (STUN/WireGuard);
  - **Gentle (multisplit)** — no fake packets, low risk;
  - **YouTube only**, **Discord only** — with dedicated hostlists;
  - **Default (`config.default`)** — the stock zapret2 strategy;
- validation with `nfqws2 --dry-run` before writing the config;
- timestamped backup of `config` on every change;
- quick toggles for `NFQWS2_ENABLE` and `FWTYPE`;
- `blockcheck2.sh` runner for finding a working strategy for your ISP
  (offers to install `bind` on Arch if `nslookup`/`host` is missing).

### Hostlists
- list of all `ipset/*.txt` files with domain counts and a preview;
- add a domain to the selected file (`a`);
- edit a file in `$EDITOR`;
- applying a preset creates missing hostlists and tops up auto-generated lists
  with new domains without dropping your own entries.

### Logs
- service logs: `journalctl -u zapret2` (systemd), syslog (OpenRC) or
  `/var/log/zapret2/current` (runit) with level filtering and follow mode;
- scrolling and pausing.

### Tests
- connectivity checks for Discord, YouTube, Google, Cloudflare and Twitch via
  `curl`;
- HTTP status, response time, OK/FAIL and the error text.

### Settings
- interface language (Russian / English);
- confirmations, dry-run validation, restart-after-apply;
- editor choice, log refresh interval;
- DNS provider selection, DNS poisoning check and applying DNS through
  NetworkManager.

## Requirements

- Linux with systemd, OpenRC or runit (including Artix, Alpine, Void and Gentoo);
- [zapret2](https://github.com/bol-van/zapret2) installed in `/opt/zapret2`
  (or set `ZAPRET2_DIR`);
- `nftables` or `iptables`, `ipset`, and `libnetfilter_queue` for zapret2;
- Rust 1.75+ and Cargo to build from source;
- `curl` for the Tests tab;
- NetworkManager (`nmcli`) for the “Apply DNS” action;
- for logs without `sudo`: membership in `systemd-journal` on systemd or read
  access to `/var/log/messages` / `/var/log/zapret2/current` on OpenRC/runit;
- root to manage the service, write `config` and install zapret2.

## Installation

Dependencies by distribution, step-by-step setup, updating and uninstalling are
covered in the [installation guide](INSTALL.md).

### Arch Linux (pacman)

A signed binary repository is available:

```bash
curl -fsSL https://kliar-creator.github.io/zapret2-tui/arch/key.gpg -o /tmp/zapret2-tui-key.gpg
sudo pacman-key --add /tmp/zapret2-tui-key.gpg
sudo pacman-key --lsign-key 0E08B0F99C70E654CEC23D3B73B648FB98AC1FA3
printf '\n[zapret2-tui]\nSigLevel = Required DatabaseRequired\nServer = https://kliar-creator.github.io/zapret2-tui/arch/$arch\n' | sudo tee -a /etc/pacman.conf
sudo pacman -Syu zapret2-tui
```

The package is named `zapret2-tui` (`sudo pacman -Rns zapret2-tui` to remove).
It can also be built locally from `packaging/arch`:

```bash
git clone https://github.com/Kliar-creator/zapret2-tui.git
cd zapret2-tui/packaging/arch
makepkg -si
```

### Debian / Ubuntu (APT repository)

```bash
sudo install -d /usr/share/keyrings
curl -fsSL https://kliar-creator.github.io/zapret2-tui/key.gpg | sudo gpg --dearmor -o /usr/share/keyrings/zapret2-tui.gpg
echo "deb [arch=amd64 signed-by=/usr/share/keyrings/zapret2-tui.gpg] https://kliar-creator.github.io/zapret2-tui stable main" | sudo tee /etc/apt/sources.list.d/zapret2-tui.list
sudo apt update
sudo apt install zapret2-tui
```

A standalone `.deb` is also attached to
[GitHub Releases](https://github.com/Kliar-creator/zapret2-tui/releases):

```bash
sudo apt install ./zapret2-tui_0.1.5-1_amd64.deb
```

### Void Linux (XBPS repository)

```bash
sudo tee /etc/xbps.d/zapret2-tui.conf >/dev/null <<'EOF'
repository=https://kliar-creator.github.io/zapret2-tui/xbps
EOF
sudo xbps-install -Sy zapret2-tui
```

On first use XBPS will ask to import the repository RSA key — confirm the
import (`Y`). Remove with `sudo xbps-remove zapret2-tui`.

The package can also be built locally:

```bash
git clone https://github.com/Kliar-creator/zapret2-tui.git
cd zapret2-tui
sudo xbps-install -Sy rust cargo xbps
./packaging/void/build-xbps.sh
```

### Gentoo Linux (OpenRC)

```bash
sudo emerge --ask dev-vcs/git dev-build/make sys-devel/gcc dev-lang/rust \
    net-firewall/nftables net-firewall/ipset net-libs/libnetfilter_queue \
    net-misc/curl net-dns/bind net-misc/networkmanager
git clone https://github.com/Kliar-creator/zapret2-tui.git
cd zapret2-tui
./install.sh
```

Gentoo uses OpenRC by default; systemd and runit are also detected
automatically. Portage packages must be installed manually before using
**Install zapret2** in the TUI. See the [installation guide](INSTALL.md) for
details.

### From source

```bash
git clone https://github.com/Kliar-creator/zapret2-tui.git
cd zapret2-tui
./install.sh
sudo zapret2-tui
```

`install.sh` builds a release binary and installs it to
`/usr/local/bin/zapret2-tui` (`PREFIX` is respected).

Manual installation:

```bash
cargo build --release --locked
sudo install -Dm755 target/release/zapret2-tui /usr/local/bin/zapret2-tui
```

User-local installation (without root):

```bash
cargo build --release --locked
install -Dm755 target/release/zapret2-tui ~/.local/bin/zapret2-tui
```

Make sure `~/.local/bin` is in `PATH`. For the root mode use
`sudo "$(command -v zapret2-tui)"`, or install the binary system-wide so that
`sudo zapret2-tui` works.

Run from the source tree:

```bash
cargo run --release
sudo ./target/release/zapret2-tui
```

## Quick start

1. Start the app with root privileges:

   ```bash
   sudo zapret2-tui
   ```

2. If zapret2 is not installed yet, open **Overview → Install zapret2**. The app
   checks `git`/`make`/`gcc`, installs `libnetfilter_queue` via
   `pacman`/`apk`/`xbps` when needed (on Gentoo install the packages from the
   guide first), clones zapret2, builds it, enables `NFQWS2_ENABLE=1` and
   `FWTYPE=nftables` (or `iptables`), runs `install_easy.sh` and starts the
   service.

3. Open **Strategy**, select **YouTube + Discord** and press `Enter`.

4. Open **Tests** and press `a` to check all targets.

5. If your ISP needs different parameters, run `blockcheck2.sh` with `b` and put
   the discovered options into `NFQWS2_OPT` (press `e` to edit `config`).

## Presets

| Preset | What it does | Hostlist |
|---|---|---|
| **YouTube + Discord** | YouTube TLS fake + multidisorder, QUIC fake, a separate gentle TLS profile for Discord and a STUN/WireGuard voice profile | `zapret-hosts-youtube-discord.txt` + `zapret-hosts-discord.txt` |
| **Gentle (multisplit)** | TLS/HTTP multisplit without fake packets; safest starting point | all redirected traffic |
| **YouTube only** | TLS + QUIC bypass for YouTube/Google Video domains | `zapret-hosts-youtube.txt` |
| **Discord only** | Gentle TLS bypass for Discord plus voice handling | `zapret-hosts-discord.txt` |
| **Default (`config.default`)** | Stock zapret2 strategy applied according to `MODE_FILTER` | — |

When a preset is applied, the app intentionally sets `MODE_FILTER=none` and
`NFQWS2_ENABLE=1`, and starts the service if it was stopped (when
“Restart after changes” is enabled). `MODE_FILTER=none` lets all candidate port
traffic reach `nfqws2`; the `--hostlist` filters inside `NFQWS2_OPT` then decide
what to desync. Without this, the empty `zapret-ip` ipsets would prevent traffic
from reaching the queue.

## Keybindings

All hotkeys work with both English and Russian (ЙЦУКЕН) keyboard layouts.

| Key | Action |
|---|---|
| `Tab` / `Shift+Tab`, `1`…`7` | switch sections |
| `↑` `↓`, `Enter` | select and run an action |
| `r` | refresh section data (Overview, Strategy, Hostlists, Logs) |
| `?` | help |
| `q`, `Ctrl+C` | quit |

**Overview:** `↑`/`↓` + `Enter` — run an action; `r` — refresh; `l` — logs.

**Strategy:** `↑`/`↓` + `Enter` — apply a preset; `e` — edit `config`;
`t` — toggle `NFQWS2_ENABLE`; `f` — toggle `FWTYPE`; `b` — `blockcheck2.sh`;
`r` — re-read `config`; `PgUp`/`PgDn` — scroll.

**Hostlists:** `↑`/`↓` + `Enter` — edit a file; `a` — add a domain;
`r` — refresh the list.

**Logs:** `↑`/`↓`, `j`/`k`, `PgUp`/`PgDn` — scroll; `End`/`G`/`f` — live mode;
`c` — clear the screen (the journal is not deleted); `r` — refresh.

**Tests:** `↑`/`↓` + `Enter` — test one target; `a` — test all.

**Settings:** `↑`/`↓` — select; `←`/`→`, `h`/`l`, `Space` or `Enter` — change.

## Settings and environment

Settings are stored in `~/.config/zapret2-tui/settings.conf`
(`$XDG_CONFIG_HOME` is respected):

```ini
# zapret2-tui settings
lang=ru
confirm=1
dry_run=1
restart_after_apply=1
editor=auto
log_refresh_ms=1500
dns=system
```

| Variable | Meaning |
|---|---|
| `ZAPRET2_DIR` | zapret2 installation directory (default `/opt/zapret2`) |
| `ZAPRET2_TUI_LANG` | initial UI language: `ru` or `en` |
| `EDITOR` / `VISUAL` | editor used when the editor setting is `auto` |

The **Check DNS** action resolves `www.youtube.com` through the system resolver,
Quad9, Cloudflare and Google using raw UDP DNS queries (no `dig` required) and
shows which resolver returns answers. **Apply DNS** changes the active
NetworkManager connection (`ipv4.dns`, `ipv4.ignore-auto-dns yes`) and brings it
up again; the **System** option restores DHCP/automatic DNS.

## How it works

- Installation directory: `/opt/zapret2` (override with `ZAPRET2_DIR`).
- Config: `/opt/zapret2/config`. The TUI changes `NFQWS2_ENABLE`, `FWTYPE` and
  the `NFQWS2_OPT` block. Before each write it creates
  `config.zapret2-tui.<timestamp>.bak`.
- Service (detected automatically):
  - systemd: `systemctl start|stop|restart|enable|disable zapret2`;
  - OpenRC: `rc-service zapret2 start|stop|restart|status`,
    `rc-update add|del zapret2`;
  - runit: `sv up|down|restart <service-dir>`; autostart is a symlink in
    `/var/service` or `/run/runit/service` without a `down` file, and disabling
    autostart creates `down` without stopping a running service.
- Hostlists: `/opt/zapret2/ipset/*.txt`.
- Logs: `journalctl -u zapret2` (systemd), syslog (OpenRC) or
  `/var/log/zapret2/current` (runit).
- Tests: `curl -sS -o /dev/null -w '%{http_code} %{time_total}' --max-time 9`.
- `FWTYPE` and `<HOSTLIST>` markers are processed by zapret2 init scripts; for
  `--dry-run` the TUI adds `--lua-init=@…/lua/*.lua` and removes the markers.

## Troubleshooting

**The YouTube website opens, but videos do not play.**
Apply **YouTube + Discord**, make sure the service is active, then restart the
browser. Video segments are served from `*.googlevideo.com`; the preset
explicitly covers `googlevideo.com`, `ytimg.com`, `ggpht.com` and related
domains. If it still fails, check DNS and run `blockcheck2.sh`.

**Discord hangs or pages load for a long time.**
Use the current **YouTube + Discord** preset: Discord has its own gentle TLS
profile and does not use the aggressive `tls_google` fake with `badsum`. If you
maintain a custom config, keep a separate Discord rule without `badsum` and
`repeats=10`.

**DNS answers look poisoned.**
Open **Settings → Check DNS**. If the system resolver returns `NXDOMAIN` or no
answers while Quad9 works, select **Quad9** and use **Apply DNS** (root
required). You can also set DNS manually with `nmcli`.

**The service does not start after applying a preset.**
Enable **Settings → Restart after changes**. The app starts the service if it
was inactive; otherwise use **Overview → Start service**.

**Logs are empty without root.**
On systemd add your user to the `systemd-journal` group and log in again; on
OpenRC/runit make sure the user can read `/var/log/messages` or
`/var/log/zapret2/current`. Alternatively run the TUI with `sudo`.

**`blockcheck2.sh` complains about missing `nslookup`.**
Install `bind` (Arch), `dnsutils` (Debian/Ubuntu), `bind-utils`
(Fedora/Void) or `bind-tools` (Alpine). On Arch the TUI offers to install
`bind` automatically.

**A preset does not help.**
Presets are starting points, not guarantees: DPI behaviour depends on the ISP
and region. Run `blockcheck2.sh` (`b`) and use the discovered parameters.

## Limitations and legal notice

- The app does not bundle zapret2 and does not bypass DPI by itself; it only
  edits its configuration and controls its service.
- The **Default** preset applies the stock strategy to all traffic according to
  `MODE_FILTER`; on slow CPUs this may be noticeable.
- DPI bypass may be restricted by law or by your provider's terms of service.
  Use the software responsibly and at your own risk. The authors provide no
  warranty; see [LICENSE](LICENSE).

## Development

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release --locked
```

The GitHub Actions workflow in `.github/workflows/ci.yml` runs the same checks
on pushes and pull requests. Pull requests and bug reports are welcome.

## License

MIT — see [LICENSE](LICENSE).
