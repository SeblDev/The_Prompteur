#!/bin/sh
# Affiche l'écran de démarrage dès que l'écran (/dev/fb0) existe (au plus 30 s).
# L'image dépend de la rotation : choix du bouton 5, sinon prompteur.conf, sinon 90.
i=0
while [ ! -e /dev/fb0 ] && [ $i -lt 300 ]; do sleep 0.1; i=$((i+1)); done
rot=$(cat /var/lib/prompteur/rotation 2>/dev/null)
[ -z "$rot" ] && rot=$(sed -n 's/^ *rotation *= *\([0-9]*\).*/\1/p' /etc/prompteur.conf 2>/dev/null)
[ "$rot" = 270 ] || rot=90
cat /usr/local/share/prompteur/demarrage-$rot.raw > /dev/fb0
