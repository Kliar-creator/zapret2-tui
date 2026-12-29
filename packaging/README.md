# Packaging

Packaging files and helpers for `zapret2-tui`.

## Layout

- `arch/PKGBUILD` — Arch Linux / AUR package definition. It builds from the
  GitHub tag `v$pkgver` using a Git source, so `sha256sums` is `SKIP`.
- `arch/.SRCINFO` — generated metadata for AUR.
- `arch/build-repo.sh` — creates a signed pacman repository (database, package
  signatures and public key) from built packages.
- `debian/build-deb.sh` — builds a `.deb` into `dist/` (run on Debian/Ubuntu).
- `void/build-xbps.sh` — builds a `.xbps` into `dist/` on Void Linux.
- `void/build-repo.sh` — creates and signs an XBPS repository from `.xbps`
  packages (preserves previously published versions).
- `void/template` — `xbps-src` template for Void Linux.
- `apt/zapret2-tui-archive-keyring.asc` — public key for the APT repository and
  the signing key certificate for the pacman repository on GitHub Pages.

## Arch Linux

A signed binary pacman repository is published at
`https://kliar-creator.github.io/zapret2-tui/arch` (the public key is
`arch/key.gpg`, and the database and packages are in `arch/x86_64/`). Users add
it once:

```bash
curl -fsSL https://kliar-creator.github.io/zapret2-tui/arch/key.gpg \
  -o /tmp/zapret2-tui-key.gpg
sudo pacman-key --add /tmp/zapret2-tui-key.gpg
sudo pacman-key --lsign-key 0E08B0F99C70E654CEC23D3B73B648FB98AC1FA3
printf '\n[zapret2-tui]\nSigLevel = Required DatabaseRequired\nServer = https://kliar-creator.github.io/zapret2-tui/arch/$arch\n' \
  | sudo tee -a /etc/pacman.conf
sudo pacman -Syu zapret2-tui
```

Build and install locally instead:

```bash
cd packaging/arch
makepkg -si
```

The package installs `/usr/bin/zapret2-tui`. Remove it with
`sudo pacman -Rns zapret2-tui`.

To rebuild and locally sign the pacman repository (for example after building a
new package):

```bash
GPG_PRIVATE_KEY="$(cat ~/.config/zapret2-tui-apt-signing-key.asc)" \
GPGKEY=0E08B0F99C70E654CEC23D3B73B648FB98AC1FA3 \
KEY_FILE=/path/to/gh-pages/arch/key.gpg \
./packaging/arch/build-repo.sh /path/to/gh-pages/arch/x86_64 \
  packaging/arch/zapret2-tui-0.1.5-1-x86_64.pkg.tar.zst
```

### Publishing to the AUR

The submission files are ready. The AUR accepts pushes over SSH; you need an
AUR account with the SSH public key added in **My Account**, then:

```bash
git clone ssh://aur@aur.archlinux.org/zapret2-tui.git
cd zapret2-tui
cp /path/to/zapret2-tui/packaging/arch/PKGBUILD .
cp /path/to/zapret2-tui/packaging/arch/.SRCINFO .
git add PKGBUILD .SRCINFO
git commit -m "zapret2-tui 0.1.5-1"
git push origin master
```

Regenerate `.SRCINFO` after changing the PKGBUILD:

```bash
cd packaging/arch
makepkg --printsrcinfo > .SRCINFO
```

When updating for a new release, bump `pkgver` here and in `Cargo.toml`, push
the new tag, then update the AUR repository.

## Debian / Ubuntu

Build a `.deb` locally (the binary is linked against glibc, so build it on the
oldest Debian/Ubuntu release you want to support; CI uses Ubuntu 22.04 and
declares `libc6 (>= 2.34)`):

```bash
./packaging/debian/build-deb.sh
# result: dist/zapret2-tui_<version>-1_<arch>.deb
```

The `.deb` is attached to the GitHub Release and published to the APT
repository on the `gh-pages` branch. Users add the repository once:

```bash
sudo install -d /usr/share/keyrings
curl -fsSL https://kliar-creator.github.io/zapret2-tui/key.gpg \
  | sudo gpg --dearmor -o /usr/share/keyrings/zapret2-tui.gpg
echo "deb [arch=amd64 signed-by=/usr/share/keyrings/zapret2-tui.gpg] https://kliar-creator.github.io/zapret2-tui stable main" \
  | sudo tee /etc/apt/sources.list.d/zapret2-tui.list
sudo apt update
sudo apt install zapret2-tui
```

## Void Linux (XBPS)

A signed XBPS repository is published at
`https://kliar-creator.github.io/zapret2-tui/xbps`. Users add it once:

```bash
sudo tee /etc/xbps.d/zapret2-tui.conf >/dev/null <<'EOF'
repository=https://kliar-creator.github.io/zapret2-tui/xbps
EOF
sudo xbps-install -Sy zapret2-tui
```

XBPS asks to import the repository RSA key on first access. The `.xbps` package
is also attached to the GitHub Release and can be installed from a local
repository:

```bash
mkdir -p "$HOME/xbps-local"
xbps-rindex -a zapret2-tui-*.xbps
sudo xbps-install -R "$HOME/xbps-local" zapret2-tui
```

Build locally on Void:

```bash
sudo xbps-install -Sy rust cargo xbps
./packaging/void/build-xbps.sh
```

Build and sign a repository:

```bash
xbps-rindex -a /path/to/repo/*.xbps
xbps-rindex -c /path/to/repo
xbps-rindex --privkey /path/to/xbps.pem \
  --signedby "Kliar-creator <Kliar-creator@users.noreply.github.com>" \
  --sign /path/to/repo
rm -f /path/to/repo/*.xbps.sig2
xbps-rindex --privkey /path/to/xbps.pem \
  --signedby "Kliar-creator <Kliar-creator@users.noreply.github.com>" \
  --sign-pkg /path/to/repo/*.xbps
```

The CI uses the `XBPS_PRIVATE_KEY_B64` repository secret: the PEM private key,
base64-encoded on one line (`base64 -w0 xbps.pem`). `build-repo.sh` can do the
indexing and signing in one step:

```bash
sh ./packaging/void/build-repo.sh dist /path/to/xbps-repo /path/to/xbps.pem
```

For an `xbps-src` build, copy `packaging/void/template` to
`void-packages/srcpkgs/zapret2-tui/template` and run
`./xbps-src pkg zapret2-tui`. Update `checksum` after pushing a new tag:

```bash
curl -fsSL https://github.com/Kliar-creator/zapret2-tui/archive/refs/tags/v0.1.5.tar.gz \
  | sha256sum
```

## Release process

1. Update `version` in `Cargo.toml`, `packaging/void/template`, and `pkgver` in
   `packaging/arch/PKGBUILD`.
2. Regenerate `packaging/arch/.SRCINFO`.
3. Commit, tag and push:

   ```bash
   git tag -a v0.1.5 -m "v0.1.5"
   git push origin main v0.1.5
   ```

4. The **Release** workflow:
   - builds `dist/zapret2-tui_<version>-1_amd64.deb` on Ubuntu 22.04;
   - creates/updates the GitHub Release and uploads the `.deb`;
   - regenerates and signs the APT repository on `gh-pages` using the
     `APT_GPG_PRIVATE_KEY` repository secret;
   - builds `zapret2-tui-<version>-1-x86_64.pkg.tar.zst` in an Arch Linux
     container, uploads it to the same release, regenerates the signed pacman
     repository on `gh-pages` (database, package signatures and public key) and
     publishes it;
   - builds `zapret2-tui-<version>_1.x86_64.xbps` in a Void Linux container,
     uploads it to the same release, updates the signed XBPS repository on
     `gh-pages` using the `XBPS_PRIVATE_KEY_B64` repository secret, and
     publishes it.
5. Update the AUR repository (`PKGBUILD` + `.SRCINFO`) once AUR registration is
   available.

The signing key was generated without a passphrase; its public part is
`apt/zapret2-tui-archive-keyring.asc` (fingerprint
`0E08 B0F9 9C70 E654 CEC2 3D3B 73B6 48FB 98AC 1FA3`) and it signs both the APT
and pacman repositories. The private key is stored in the GitHub secret
`APT_GPG_PRIVATE_KEY` and a local backup is at
`~/.config/zapret2-tui-apt-signing-key.asc`. Keep a secure backup of the private
key outside the repository.
