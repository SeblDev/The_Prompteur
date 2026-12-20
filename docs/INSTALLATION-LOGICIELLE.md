# Installer le prompteur sur un nouveau Raspberry Pi

Compter **15 minutes** avec le paquet tout prêt, ou de 30 à 40 minutes sur un Pi 1 s'il faut compiler. Internet n'est nécessaire que pendant l'installation ; l'Ethernet est le plus simple.

Tous les Raspberry Pi conviennent, du Pi 1 B+ au Pi 5, ainsi que les Pi Zero.

## 1. Préparer la carte SD

1. Installer **Raspberry Pi Imager** sur le PC : https://www.raspberrypi.com/software/
2. Choisir le modèle du Pi, puis le système **Raspberry Pi OS Lite (32-bit)**.
   - Le 32 bits est **obligatoire sur un Pi 1 ou un Pi Zero**, et conseillé partout : c'est lui que vise le paquet tout prêt.
   - La version Lite démarre plus vite. La version Desktop marche aussi : l'installeur fait alors démarrer le Pi en mode console.
3. Choisir la carte SD (8 Go ou plus), puis ouvrir **Modifier les réglages** :
   - nom d'hôte, par exemple `prompteur` ;
   - nom d'utilisateur et mot de passe ;
   - Wi-Fi si besoin ;
   - onglet Services : **activer SSH**.
4. Écrire la carte, la mettre dans le Pi, brancher l'écran, l'Ethernet puis l'alimentation.

## 2. Se connecter au Pi depuis le PC

Dans PowerShell, sur le PC :

```powershell
ssh UTILISATEUR@prompteur.local
```

Si le nom ne répond pas, chercher l'adresse IP du Pi sur la page de la box (appareil nommé `prompteur`), puis `ssh UTILISATEUR@192.168.1.xx`.

Facultatif, pour ne plus taper le mot de passe SSH, sur le PC :

```powershell
ssh-keygen -t ed25519
type $env:USERPROFILE\.ssh\id_ed25519.pub | ssh UTILISATEUR@prompteur.local "mkdir -p ~/.ssh && cat >> ~/.ssh/authorized_keys"
```

## 3. Installer le prompteur

### Méthode A : le paquet tout prêt (recommandé)

Sur le Pi, une seule ligne télécharge la dernière version depuis GitHub, la décompresse et l'installe :

```bash
curl -L https://github.com/SeblDev/The_Prompteur/releases/latest/download/prompteur-armhf.tar.gz | tar xz && cd prompteur && ./installer.sh
```

Le paquet contient le programme déjà compilé pour Raspberry Pi OS 32 bits (Trixie). Il n'y a donc rien à compiler : quelques minutes suffisent, même sur un Pi 1.

Si le programme précompilé ne convient pas, par exemple sur un système 64 bits ou plus ancien, l'installeur le détecte et compile tout seul à partir des sources, qui sont aussi dans le paquet.

### Méthode B : depuis les sources

```bash
sudo apt install -y git
git clone https://github.com/SeblDev/The_Prompteur.git
cd The_Prompteur
./installer.sh
```

L'installeur télécharge alors Rust et compile sur le Pi : de 2 à 4 minutes sur un Pi 3, et de 4 à 20 minutes sur un Pi 1.

## 4. Ce que fait `installer.sh`

- installe `poppler-utils`, pour lire les PDF, et compile le programme si besoin ;
- installe `/usr/local/bin/prompteur`, `/etc/prompteur.conf` (sans écraser un réglage existant) et le service `prompteur.service` ;
- installe l'écran de démarrage, une main « rock » en pixel art ;
- fait démarrer le Pi en mode console et libère le premier écran (tty1) pour le prompteur ;
- déclare les **3 boutons du pad** et le **bouton de rotation** dans `/boot/firmware/config.txt` (GPIO 17, 27, 22 et 24) ; les lignes d'un ancien pédalier 4 ou 5 boutons sont remplacées ;
- règle l'écran en 1280×720, sans mise en veille ni curseur, dans `cmdline.txt`.

On peut relancer `installer.sh` sans risque, par exemple après une mise à jour : il ne refait que ce qui manque. Pour forcer la compilation : `COMPILER=1 ./installer.sh`.

## 5. Premier démarrage

```bash
sudo reboot
```

Au redémarrage :
1. la main « rock » s'affiche pendant le démarrage ;
2. puis l'écran **« Aucun morceau »** apparaît.

S'il est à l'envers, appuyer sur le **bouton de rotation** ou sur la touche 5 d'un clavier USB : l'écran se retourne, et ce choix est gardé.

Ensuite, brancher une clé USB qui contient un dossier `PROMPTEUR` : voir le README, section « Préparer la clé USB ».

## 6. Vérifications

```bash
systemctl is-active prompteur                       # doit répondre « active »
journalctl -u prompteur -n 30                       # journal du programme
grep -c "gpio-key" /boot/firmware/config.txt        # doit répondre 4
vcgencmd get_throttled                              # 0x0 = alimentation correcte
```

Pour garder le journal même après une coupure de courant, ce qui aide à comprendre un éventuel blocage :

```bash
sudo mkdir -p /var/log/journal && sudo systemctl restart systemd-journald
```

## 7. Mettre à jour

Relancer simplement la méthode A : le nouveau paquet remplace le programme, sans toucher aux morceaux ni aux réglages. Puis `sudo reboot`.

## 8. Désinstaller

```bash
sudo systemctl disable --now prompteur prompteur-demarrage
sudo rm -f /usr/local/bin/prompteur /usr/local/bin/prompteur-demarrage /etc/systemd/system/prompteur*.service
sudo rm -rf /usr/local/share/prompteur /var/lib/prompteur
sudo systemctl enable getty@tty1
```

Les lignes ajoutées dans `/boot/firmware/config.txt`, sous `# --- prompteur ---`, peuvent être effacées à la main.

---

*Documentation rédigée avec Claude (Anthropic), projet [The Prompteur](https://github.com/SeblDev/The_Prompteur).*
