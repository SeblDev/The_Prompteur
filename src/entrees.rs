//! Lecture du pédalier et des claviers via /dev/input/event* (aucune dépendance).
//!
//! Les 3 boutons du pad et le bouton de rotation sont déclarés au noyau par
//! l'overlay « gpio-key » : ils deviennent les touches F1, F2, F3 et F5. Un clavier
//! USB ou une pédale « tourne-page » du commerce fonctionnent donc aussi.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{BufRead, Read};
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Touche {
    /// Bouton 1 (gauche) : page précédente ; maintenu : morceaux précédents ; liste : monter.
    B1,
    /// Bouton 2 (central) : valider dans une liste ; maintenu : liste des morceaux / retour.
    B2,
    /// Bouton 3 (droite) : page suivante ; maintenu : morceaux suivants ; liste : descendre.
    B3,
    /// Bouton de rotation (sur le wedge) : retourne l'écran de 180°.
    Rotation,
    /// Échap : ouvre directement la liste des morceaux.
    Liste,
}
pub enum Evt {
    Appui(Touche),
    Relache(Touche),
    /// Commande directe (simulation) : touche + appui long ?
    Direct(Touche, bool),
    ImportDossier(PathBuf),
    Fin,
}

fn touche_de(code: u16) -> Option<Touche> {
    Some(match code {
        // Chiffres : rangée du haut (codes 2 à 6) et pavé numérique (79, 80, 81, 76).
        59 | 105 | 104 | 103 | 14 | 2 | 79 => Touche::B1, // F1, Gauche, Page préc., Haut, Retour arrière, 1
        60 | 28 | 96 | 3 | 80 => Touche::B2,              // F2, Entrée (et celle du pavé), 2
        61 | 106 | 109 | 108 | 57 | 4 | 81 => Touche::B3, // F3, Droite, Page suiv., Bas, Espace, 3
        62 | 63 | 5 | 6 | 75 | 76 => Touche::Rotation,       // F4, F5 (bouton du wedge), 4, 5
        1 => Touche::Liste,                               // Échap
        _ => return None,
    })
}

const TAILLE_EVT: usize = if cfg!(target_pointer_width = "64") { 24 } else { 16 };

fn lire_peripherique(chemin: PathBuf, tx: Sender<Evt>, ouverts: Arc<Mutex<HashSet<PathBuf>>>) {
    if let Ok(mut f) = File::open(&chemin) {
        let mut b = [0u8; TAILLE_EVT];
        let o = TAILLE_EVT - 8;
        while f.read_exact(&mut b).is_ok() {
            let genre = u16::from_le_bytes([b[o], b[o + 1]]);
            let code = u16::from_le_bytes([b[o + 2], b[o + 3]]);
            let valeur = i32::from_le_bytes([b[o + 4], b[o + 5], b[o + 6], b[o + 7]]);
            if genre != 1 {
                continue; // EV_KEY seulement
            }
            if let Some(t) = touche_de(code) {
                let e = match valeur {
                    1 => Evt::Appui(t),
                    0 => Evt::Relache(t),
                    _ => continue, // répétition auto du noyau : ignorée
                };
                if tx.send(e).is_err() {
                    return;
                }
            }
        }
    }
    ouverts.lock().unwrap().remove(&chemin);
}

/// Surveille /dev/input : les périphériques branchés à chaud sont pris en compte.
pub fn demarrer(tx: Sender<Evt>) {
    let ouverts: Arc<Mutex<HashSet<PathBuf>>> = Arc::default();
    thread::spawn(move || loop {
        if let Ok(rd) = fs::read_dir("/dev/input") {
            for e in rd.flatten() {
                let p = e.path();
                if !e.file_name().to_string_lossy().starts_with("event") {
                    continue;
                }
                if ouverts.lock().unwrap().insert(p.clone()) {
                    let (tx, ouv) = (tx.clone(), ouverts.clone());
                    thread::spawn(move || lire_peripherique(p, tx, ouv));
                }
            }
        }
        thread::sleep(Duration::from_secs(3));
    });
}

/// Simulation : une commande par ligne sur l'entrée standard.
/// « 1 » à « 3 » = appui court, « 1l » à « 3l » = appui long, « 1d » / « 1u » = bouton
/// enfoncé / relâché, « 5 » = rotation,
/// « import DOSSIER » = importe un dossier comme une clé USB, « q » = quitter.
pub fn demarrer_stdin(tx: Sender<Evt>) {
    thread::spawn(move || {
        for ligne in std::io::stdin().lock().lines().map_while(Result::ok) {
            let l = ligne.trim();
            let long = l.ends_with('l') && l.len() == 2;
            // « 1d » / « 1u » : bouton enfoncé / relâché (pour tester les appuis maintenus).
            let t = match &l[..l.len().min(1)] {
                "1" => Some(Touche::B1),
                "2" => Some(Touche::B2),
                "3" => Some(Touche::B3),
                _ => None,
            };
            if let (Some(t), true) = (t, l.len() == 2) {
                let e = match &l[1..] {
                    "d" => Some(Evt::Appui(t)),
                    "u" => Some(Evt::Relache(t)),
                    _ => None,
                };
                if let Some(e) = e {
                    if tx.send(e).is_err() {
                        return;
                    }
                    continue;
                }
            }
            let e = match &l[..l.len().min(1)] {
                _ if l.starts_with("import ") => Evt::ImportDossier(PathBuf::from(l[7..].trim())),
                "1" => Evt::Direct(Touche::B1, long),
                "2" => Evt::Direct(Touche::B2, long),
                "3" => Evt::Direct(Touche::B3, long),
                "5" => Evt::Direct(Touche::Rotation, false),
                "q" => break,
                _ => continue,
            };
            if tx.send(e).is_err() {
                return;
            }
        }
        let _ = tx.send(Evt::Fin);
    });
}
