# Packaging

Packaging files and helpers for `zapret2-tui`.

## Layout

- `arch/PKGBUILD` — Arch Linux / AUR package definition. It builds from the
  GitHub tag `v$pkgver` using a Git source, so `sha256sums` is `SKIP`.
- `arch/.SRCINFO` — generated metadata for AUR.
- `debian/build-deb.sh` — builds a `.deb` into `dist/` (run on Debian/Ubuntu).
- `apt/zapret2-tui-archive-keyring.asc` — public key used to verify the APT
  repository hosted on GitHub Pages.

## Arch Linux

Build and install locally:

```bash
cd packaging/arch
makepkg -si
```

The package installs `/usr/bin/zaprettui`. Remove it with
`sudo pacman -Rns zapret2-tui`.

### Publishing to the AUR

The AUR accepts pushes over SSH. You need an AUR account with an SSH public key
added in **My Account**, then:

```bash
git clone ssh://aur@aur.archlinux.org/zapret2-tui.git
cd zapret2-tui
cp /path/to/zapret2-tui/packaging/arch/PKGBUILD .
cp /path/to/zapret2-tui/packaging/arch/.SRCINFO .
git add PKGBUILD .SRCINFO
git commit -m "zapret2-tui 0.1.0-1"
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
   git tag -a v0.1.0 -m "v0.1.0"
   git push origin main v0.1.0
   ```

4. The **Release** workflow:
   - builds `dist/zapret2-tui_<version>-1_amd64.deb` on Ubuntu 22.04;
   - creates/updates the GitHub Release and uploads the `.deb`;
   - regenerates and signs the APT repository on `gh-pages` using the
     `APT_GPG_PRIVATE_KEY` repository secret;
   - builds `zapret2-tui-<version>-1-x86_64.pkg.tar.zst` in an Arch Linux
     container and uploads it to the same release.
5. Update the AUR repository (`PKGBUILD` + `.SRCINFO`).

The APT signing key was generated without a passphrase; its public part is
`apt/zapret2-tui-archive-keyring.asc` (fingerprint
`0E08 B0F9 9C70 E654 CEC2 3D3B 73B6 48FB 98AC 1FA3`). The private key is stored
in the GitHub secret `APT_GPG_PRIVATE_KEY` and a local backup is at
`~/.config/zapret2-tui-apt-signing-key.asc`. Keep a secure backup of the private
key outside the repository.
