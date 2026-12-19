//! Lecture du pédalier et des claviers via /dev/input/event* (aucune dépendance).
//!
//! Les 5 boutons GPIO sont déclarés au noyau par l'overlay « gpio-key » : ils
//! deviennent des touches F1 à F5. Un clavier USB ou une pédale « tourne-page »
//! du commerce fonctionnent donc aussi, sans rien changer.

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
    /// Bouton 1 : page précédente (appui long : début du morceau ; liste : retour).
    B1,
    /// Bouton 2 : morceau précédent.
    B2,
    /// Bouton 3 : morceau suivant.
    B3,
    /// Bouton 4 : page suivante (appui long : liste des morceaux ; liste : ouvrir).
    B4,
    /// Bouton 5 : retourne l'écran de 180°.
    B5,
    PagePrec,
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
        // Chiffres 1 à 5 : rangée du haut (codes 2 à 6) et pavé numérique (79, 80, 81, 75, 76).
        59 | 102 | 14 | 2 | 79 => Touche::B1,                  // F1, Début, Retour arrière, 1
        60 | 103 | 3 | 80 => Touche::B2,                       // F2, Haut, 2
        61 | 108 | 4 | 81 => Touche::B3,                       // F3, Bas, 3
        62 | 57 | 28 | 96 | 106 | 109 | 5 | 75 => Touche::B4,  // F4, Espace, Entrée, Droite, Page suiv., 4
        63 | 6 | 76 => Touche::B5,                             // F5, 5
        105 | 104 => Touche::PagePrec,           // Gauche, Page préc.
        1 => Touche::Liste,                      // Échap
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
/// « 1 » à « 4 » = appui court, « 1l » / « 4l » = appui long, « p » = page précédente,
/// « import DOSSIER » = importe un dossier comme une clé USB, « q » = quitter.
pub fn demarrer_stdin(tx: Sender<Evt>) {
    thread::spawn(move || {
        for ligne in std::io::stdin().lock().lines().map_while(Result::ok) {
            let l = ligne.trim();
            let long = l.ends_with('l') && l.len() == 2;
            let e = match &l[..l.len().min(1)] {
                _ if l.starts_with("import ") => Evt::ImportDossier(PathBuf::from(l[7..].trim())),
                "1" => Evt::Direct(Touche::B1, long),
                "2" => Evt::Direct(Touche::B2, long),
                "3" => Evt::Direct(Touche::B3, long),
                "4" => Evt::Direct(Touche::B4, long),
                "5" => Evt::Direct(Touche::B5, false),
                "p" => Evt::Direct(Touche::PagePrec, false),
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
