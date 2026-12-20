#!/bin/bash
# Installation du prompteur sur Raspberry Pi OS (Bookworm, Trixie…), 32 ou 64 bits,
# version Lite ou Desktop, du Pi 1 au Pi 5.
# À lancer en utilisateur normal depuis le dossier du projet :  ./installer.sh
set -euo pipefail
cd "$(dirname "$0")"

BOOT=/boot/firmware
[ -d "$BOOT" ] || BOOT=/boot
MARQUEUR="# --- prompteur ---"

MODELE=$(tr -d '\0' < /proc/device-tree/model 2>/dev/null || echo "Raspberry Pi")
echo "==> Raspberry : $MODELE ($(dpkg --print-architecture))"

# Programme déjà compilé (archive de release, bin/prompteur) : utilisable tel quel sur
# Raspberry Pi OS 32 bits récent (Trixie). Sinon (64 bits, Bookworm…), on compile sur le Pi.
# Pour forcer la compilation : COMPILER=1 ./installer.sh
BINAIRE=""
if [ "${COMPILER:-0}" != 1 ] && [ -x bin/prompteur ] && bin/prompteur -h >/dev/null 2>&1; then
    BINAIRE=bin/prompteur
    echo "    Programme précompilé utilisable : pas de compilation."
fi

echo "==> Paquets système (poppler-utils pour lire les PDF)"
sudo apt-get update
if [ -n "$BINAIRE" ]; then
    sudo apt-get install -y poppler-utils
else
    sudo apt-get install -y poppler-utils build-essential curl
fi

echo "==> Démarrage en mode console (le bureau reste installé mais ne se lance plus)"
if [ "$(systemctl get-default)" = "graphical.target" ]; then
    sudo systemctl set-default multi-user.target
    echo "    Pour retrouver le bureau plus tard : sudo systemctl set-default graphical.target"
fi

if [ -z "$BINAIRE" ]; then
    echo "==> Rust (téléchargement officiel ; sur un Pi 1 cela prend quelques minutes)"
    if ! command -v cargo >/dev/null 2>&1; then
        if [ ! -x "$HOME/.cargo/bin/cargo" ]; then
            curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
        fi
        export PATH="$HOME/.cargo/bin:$PATH"
    fi
    echo "==> Compilation sur le Pi"
    echo "    Compter 2 à 4 min sur un Pi 3, 4 à 20 min sur un Pi 1. Ne pas débrancher."
    CARGO_BUILD_JOBS=1 cargo build --release
    BINAIRE=target/release/prompteur
fi

echo "==> Installation"
sudo install -m 755 "$BINAIRE" /usr/local/bin/prompteur
[ -f /etc/prompteur.conf ] || sudo install -m 644 systeme/prompteur.conf /etc/prompteur.conf
sudo mkdir -p /var/lib/prompteur
sudo install -m 644 systeme/prompteur.service /etc/systemd/system/prompteur.service
sudo systemctl daemon-reload
sudo systemctl disable getty@tty1.service >/dev/null 2>&1 || true
sudo systemctl enable prompteur.service

echo "==> Écran de démarrage (main rock en pixel art)"
sudo install -D -m 644 systeme/demarrage/demarrage-90.raw /usr/local/share/prompteur/demarrage-90.raw
sudo install -D -m 644 systeme/demarrage/demarrage-270.raw /usr/local/share/prompteur/demarrage-270.raw
sudo install -m 755 systeme/demarrage/prompteur-demarrage.sh /usr/local/bin/prompteur-demarrage
sudo install -m 644 systeme/prompteur-demarrage.service /etc/systemd/system/prompteur-demarrage.service
sudo systemctl daemon-reload
sudo systemctl enable prompteur-demarrage.service
sudo rm -f /usr/local/share/prompteur/demarrage.raw   # image de la toute première version

echo "==> Pad 3 boutons (GPIO 17, 27, 22) + bouton de rotation (GPIO 24) : $BOOT/config.txt"
if ! grep -q "$MARQUEUR" "$BOOT/config.txt"; then
    printf '\n%s\ndisable_splash=1\n' "$MARQUEUR" | sudo tee -a "$BOOT/config.txt" >/dev/null
fi
# On retire les lignes des boutons des versions précédentes (pédalier 4 ou 5 boutons),
# puis on remet les lignes à jour juste sous le marqueur.
sudo sed -i -e '/^dtoverlay=gpio-key,.*label=\(bouton[0-9]\|rotation\)/d' \
            -e '/^# [0-9] boutons entre GPIO et masse/d' \
            -e '/^# Boutons entre GPIO et masse/d' "$BOOT/config.txt"
BOUTONS=$(mktemp)
cat > "$BOUTONS" <<EOF
# Boutons entre GPIO et masse, résistances de rappel internes du Pi.
dtoverlay=gpio-key,gpio=17,active_low=1,gpio_pull=up,keycode=59,label=bouton1
dtoverlay=gpio-key,gpio=27,active_low=1,gpio_pull=up,keycode=60,label=bouton2
dtoverlay=gpio-key,gpio=22,active_low=1,gpio_pull=up,keycode=61,label=bouton3
dtoverlay=gpio-key,gpio=24,active_low=1,gpio_pull=up,keycode=63,label=rotation
EOF
sudo sed -i "/^$MARQUEUR\$/r $BOUTONS" "$BOOT/config.txt"
rm -f "$BOUTONS"

echo "==> Écran 720p, pas de mise en veille ni de curseur : $BOOT/cmdline.txt"
CMD=$(cat "$BOOT/cmdline.txt")
for p in "video=HDMI-A-1:1280x720@60" consoleblank=0 vt.global_cursor_default=0 quiet loglevel=3 logo.nologo; do
    case " $CMD " in *" ${p%%=*}="*|*" $p "*) ;; *) CMD="$CMD $p" ;; esac
done
echo "$CMD" | sudo tee "$BOOT/cmdline.txt" >/dev/null

echo
echo "Terminé. Redémarre le Pi :  sudo reboot"
echo "Journal en cas de souci :   journalctl -u prompteur -f"
