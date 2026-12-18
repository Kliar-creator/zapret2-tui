# Packaging

Packaging files and helpers for `zapret2-tui`.

## Layout

- `arch/PKGBUILD` — Arch Linux / AUR package definition. It builds from the
  GitHub tag `v$pkgver` using a Git source, so `sha256sums` is `SKIP`.
- `arch/.SRCINFO` — generated metadata for AUR.
- `arch/build-repo.sh` — creates a signed pacman repository (database, package
  signatures and public key) from built packages.
- `debian/build-deb.sh` — builds a `.deb` into `dist/` (run on Debian/Ubuntu).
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
  packaging/arch/zapret2-tui-0.1.1-1-x86_64.pkg.tar.zst
```

### Publishing to the AUR

AUR registration is currently closed by the AUR maintainers. Once it reopens,
the submission files are ready. The AUR accepts pushes over SSH; you need an AUR
account with the SSH public key added in **My Account**, then:

```bash
git clone ssh://aur@aur.archlinux.org/zapret2-tui.git
cd zapret2-tui
cp /path/to/zapret2-tui/packaging/arch/PKGBUILD .
cp /path/to/zapret2-tui/packaging/arch/.SRCINFO .
git add PKGBUILD .SRCINFO
git commit -m "zapret2-tui 0.1.1-1"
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

## Release process

1. Update `version` in `Cargo.toml` and `pkgver` in `packaging/arch/PKGBUILD`.
2. Regenerate `packaging/arch/.SRCINFO`.
3. Commit, tag and push:

   ```bash
   git tag -a v0.1.1 -m "v0.1.1"
   git push origin main v0.1.1
   ```

4. The **Release** workflow:
   - builds `dist/zapret2-tui_<version>-1_amd64.deb` on Ubuntu 22.04;
   - creates/updates the GitHub Release and uploads the `.deb`;
   - regenerates and signs the APT repository on `gh-pages` using the
     `APT_GPG_PRIVATE_KEY` repository secret;
   - builds `zapret2-tui-<version>-1-x86_64.pkg.tar.zst` in an Arch Linux
     container, uploads it to the same release, regenerates the signed pacman
     repository on `gh-pages` (database, package signatures and public key) and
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
