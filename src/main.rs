//! Prompteur de scène pour Raspberry Pi (dès le Pi 1 B+).
//!
//! Usage :
//!   prompteur [--config /etc/prompteur.conf]
//!   prompteur --simulation DOSSIER [--taille 720x1280]   (test sur PC, sans écran)

mod app;
mod bibliotheque;
mod config;
mod ecran;
mod entrees;
mod pdf;

use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use app::App;
use config::Config;
use ecran::{Framebuffer, Sortie};
use entrees::{Evt, Touche};

/// Bouton 1 ou 3 maintenu : intervalle entre deux morceaux pendant le défilement.
const DEFILEMENT_MS: u64 = 600;

struct Tenue {
    t: Touche,
    debut: Instant,
    attend_long: bool,
    long_fait: bool,
    derniere: Instant,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut chemin_conf = PathBuf::from("/etc/prompteur.conf");
    let mut simulation: Option<PathBuf> = None;
    let mut taille = (720usize, 1280usize);
    let mut i = 1;
    while i < args.len() {
        let suivant = args.get(i + 1).cloned().unwrap_or_default();
        match args[i].as_str() {
            "--config" => chemin_conf = PathBuf::from(&suivant),
            "--simulation" => simulation = Some(PathBuf::from(&suivant)),
            "--taille" => {
                if let Some((w, h)) = suivant.split_once('x') {
                    taille = (w.parse().unwrap_or(720), h.parse().unwrap_or(1280));
                }
            }
            "-h" | "--help" => {
                println!("prompteur [--config FICHIER] [--simulation DOSSIER [--taille LxH]]");
                return;
            }
            a => {
                eprintln!("argument inconnu : {a}");
                std::process::exit(2);
            }
        }
        i += 2;
    }

    let mut cfg = Config::default();
    if let Some(d) = &simulation {
        cfg.bibliotheque = d.join("bibliotheque");
        cfg.cache = d.join("cache");
        cfg.etat = d.join("etat");
    }
    cfg.appliquer_fichier(&chemin_conf);
    let conf_cle = cfg.bibliotheque.join("prompteur.conf");
    cfg.appliquer_fichier(&conf_cle);
    let _ = fs::create_dir_all(&cfg.bibliotheque);
    let _ = fs::create_dir_all(&cfg.cache);
    // Le bouton de rotation a pu retourner l'écran : ce choix (fichier « rotation » à côté du
    // fichier d'état) l'emporte sur le réglage du fichier de configuration.
    // Pour revenir au réglage : sudo rm /var/lib/prompteur/rotation
    if let Ok(t) = fs::read_to_string(cfg.etat.with_file_name("rotation")) {
        if let Ok(r @ (0 | 90 | 180 | 270)) = t.trim().parse::<u32>() {
            cfg.rotation = Some(r);
        }
    }

    let sortie = match &simulation {
        Some(d) => {
            let _ = fs::create_dir_all(d);
            Sortie::Fichiers { dossier: d.clone(), n: 0, w: taille.0, h: taille.1 }
        }
        None => loop {
            match Framebuffer::ouvrir(&cfg.framebuffer, &cfg.tty, cfg.rotation) {
                Ok(f) => break Sortie::Ecran(f),
                Err(e) => {
                    eprintln!("{e} ; nouvel essai dans 3 s");
                    thread::sleep(Duration::from_secs(3));
                }
            }
        },
    };

    let (tx, rx) = mpsc::channel();
    if simulation.is_some() {
        entrees::demarrer_stdin(tx);
    } else {
        entrees::demarrer(tx);
    }

    let sim = simulation.is_some();
    let mut app = App::nouveau(cfg, sortie, sim);
    app.recharger(true);
    app.dessiner();

    let long = Duration::from_millis(app.cfg.appui_long_ms);
    let mut tenues: Vec<Tenue> = Vec::new();
    let mut disques_connus: HashSet<String> = HashSet::new();
    let mut prochain_usb = Instant::now();

    loop {
        let attente = Duration::from_millis(if tenues.is_empty() { 500 } else { 25 });
        let mut sale = false;
        match rx.recv_timeout(attente) {
            Ok(Evt::Appui(t)) => {
                // Heure de l'appui prise à la réception de l'événement (et non avant
                // l'attente) : sinon un appui court pouvait passer pour un appui long.
                let maintenant = Instant::now();
                if !tenues.iter().any(|h| h.t == t) {
                    let attend_long = app.a_long(t);
                    if !attend_long {
                        app.action(t, false);
                        sale = true;
                    }
                    tenues.push(Tenue { t, debut: maintenant, attend_long, long_fait: false, derniere: maintenant });
                }
            }
            Ok(Evt::Relache(t)) => {
                if let Some(i) = tenues.iter().position(|h| h.t == t) {
                    let h = tenues.remove(i);
                    if h.attend_long && !h.long_fait {
                        app.action(t, false);
                        sale = true;
                    }
                    if app.relache(t) {
                        sale = true;
                    }
                }
            }
            Ok(Evt::Direct(t, l)) => {
                app.action(t, l);
                app.relache(t);
                sale = true;
            }
            Ok(Evt::ImportDossier(p)) => {
                app.importer_dossier(&p);
                sale = true;
            }
            Ok(Evt::Fin) | Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {}
        }

        let maintenant = Instant::now();
        for h in tenues.iter_mut() {
            if h.attend_long {
                if !h.long_fait && maintenant - h.debut >= long {
                    h.long_fait = true;
                    h.derniere = maintenant;
                    app.action(h.t, true);
                    sale = true;
                } else if h.long_fait
                    && app.long_repetable(h.t)
                    && maintenant - h.derniere >= Duration::from_millis(DEFILEMENT_MS)
                {
                    // Bouton toujours enfoncé : un morceau de plus à chaque intervalle.
                    h.derniere = maintenant;
                    app.action(h.t, true);
                    sale = true;
                }
            } else if app.repetable(h.t)
                && maintenant - h.debut >= Duration::from_millis(450)
                && maintenant - h.derniere >= Duration::from_millis(110)
            {
                h.derniere = maintenant;
                app.action(h.t, false);
                sale = true;
            }
        }
        if app.tick(maintenant) {
            sale = true;
        }

        if !sim && maintenant >= prochain_usb {
            let presents: HashSet<String> = bibliotheque::disques_usb().into_iter().collect();
            for d in presents.difference(&disques_connus) {
                thread::sleep(Duration::from_millis(1500)); // laisse le noyau voir les partitions
                app.importer_cle(d);
                tenues.clear(); // (l'import rouvre le morceau : fin d'un éventuel défilement)
                sale = true;
            }
            disques_connus = presents;
            prochain_usb = Instant::now() + Duration::from_secs(2);
        }

        if app.fin {
            app.dessiner();
            break;
        }
        if sale {
            app.dessiner();
        }
    }
}
