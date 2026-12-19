#!/bin/bash
# Fabrique l'archive de release, à lancer SUR UN PI en Raspberry Pi OS 32 bits (Trixie),
# depuis le dossier du projet :  ./outils/faire_paquet.sh
# Résultat : dist/prompteur-armhf.tar.gz (à joindre à une release GitHub).
set -euo pipefail
cd "$(dirname "$0")/.."
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
CARGO_BUILD_JOBS=1 cargo build --release
rm -rf dist && mkdir -p dist/prompteur/bin
cp target/release/prompteur dist/prompteur/bin/
cp -r installer.sh README.md LICENSE Cargo.toml Cargo.lock src assets systeme outils docs dist/prompteur/
echo "$VERSION" > dist/prompteur/VERSION
tar -C dist -czf dist/prompteur-armhf.tar.gz prompteur
rm -rf dist/prompteur
echo "Archive prête : dist/prompteur-armhf.tar.gz (version $VERSION)"
