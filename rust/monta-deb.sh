#!/bin/sh
# Compila e monta o .deb. Precisa do Rust, do Node e, no Ubuntu ou Mint: libwebkit2gtk-4.1-dev librsvg2-dev
set -e
cd "$(dirname "$0")"
./baixa-modelos.sh
cargo build --release --locked
npx --yes @tauri-apps/cli@2 bundle --bundles deb
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
ORIGEM=target/release/bundle/deb/Polpa_${V}_amd64.deb
# o empacotador do Tauri comprime com gzip; em xz o arquivo fica uns 10% menor
D=$(mktemp -d)
dpkg-deb -R "$ORIGEM" "$D/p"
install -Dm644 licencas.txt "$D/p/usr/share/doc/polpa/copyright"
sed -i 's/^Depends: .*/&, xdg-utils/; s/^Maintainer: .*/Maintainer: rmveiga80 <https:\/\/github.com\/rmveiga80\/polpa>/' "$D/p/DEBIAN/control"
(cd "$D/p" && find usr -type f -exec md5sum {} + > DEBIAN/md5sums)
dpkg-deb --root-owner-group -Zxz -z3 -b "$D/p" "target/polpa_${V}_amd64.deb"
