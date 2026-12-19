//! Lecture du fichier de configuration (format « cle = valeur »).

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Config {
    /// None = automatique (rotation de 90° si l'écran est plus large que haut).
    pub rotation: Option<u32>,
    /// Texte clair sur fond noir (inverse les couleurs des PDF).
    pub inversion: bool,
    /// Supprime les marges blanches des PDF pour agrandir le texte.
    pub recadrage: bool,
    /// « page » : une page PDF = un écran ; « largeur » : texte plus grand, page coupée en écrans.
    pub ajustement_largeur: bool,
    pub appui_long_ms: u64,
    /// Sur la dernière page, « Play » passe au morceau suivant.
    pub derniere_page_vers_suivant: bool,
    pub afficher_suivant: bool,
    pub bibliotheque: PathBuf,
    pub cache: PathBuf,
    pub etat: PathBuf,
    pub framebuffer: String,
    pub tty: String,
    /// Taille (en pixels, grand côté) du rendu PDF avant réduction.
    pub resolution_rendu: u32,
    pub dossier_cle: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            rotation: None,
            inversion: true,
            recadrage: true,
            ajustement_largeur: false,
            appui_long_ms: 700,
            derniere_page_vers_suivant: false,
            afficher_suivant: true,
            bibliotheque: PathBuf::from("/var/lib/prompteur/bibliotheque"),
            cache: PathBuf::from("/var/lib/prompteur/cache"),
            etat: PathBuf::from("/var/lib/prompteur/etat"),
            framebuffer: "/dev/fb0".into(),
            tty: "/dev/tty1".into(),
            resolution_rendu: 1600,
            dossier_cle: "PROMPTEUR".into(),
        }
    }
}

fn booleen(v: &str) -> Option<bool> {
    match v.to_lowercase().as_str() {
        "oui" | "yes" | "true" | "1" | "on" | "vrai" => Some(true),
        "non" | "no" | "false" | "0" | "off" | "faux" => Some(false),
        _ => None,
    }
}

impl Config {
    /// Applique un fichier s'il existe ; les clés inconnues sont signalées et ignorées.
    pub fn appliquer_fichier(&mut self, chemin: &Path) {
        let Ok(texte) = fs::read_to_string(chemin) else { return };
        for (no, ligne) in texte.lines().enumerate() {
            let ligne = ligne.split('#').next().unwrap_or("").trim();
            if ligne.is_empty() {
                continue;
            }
            let Some((cle, val)) = ligne.split_once('=') else {
                eprintln!("{}:{} : ligne ignorée", chemin.display(), no + 1);
                continue;
            };
            if !self.appliquer(cle.trim(), val.trim()) {
                eprintln!("{}:{} : réglage inconnu ou invalide « {} »", chemin.display(), no + 1, ligne);
            }
        }
    }

    fn appliquer(&mut self, cle: &str, v: &str) -> bool {
        match cle {
            "rotation" => {
                if v == "auto" {
                    self.rotation = None;
                    return true;
                }
                match v.parse::<u32>() {
                    Ok(r @ (0 | 90 | 180 | 270)) => self.rotation = Some(r),
                    _ => return false,
                }
            }
            "inversion" => match booleen(v) { Some(b) => self.inversion = b, None => return false },
            "recadrage" => match booleen(v) { Some(b) => self.recadrage = b, None => return false },
            "derniere_page_vers_suivant" => match booleen(v) {
                Some(b) => self.derniere_page_vers_suivant = b,
                None => return false,
            },
            "afficher_suivant" => match booleen(v) { Some(b) => self.afficher_suivant = b, None => return false },
            "ajustement" => match v {
                "page" => self.ajustement_largeur = false,
                "largeur" => self.ajustement_largeur = true,
                _ => return false,
            },
            "appui_long_ms" => match v.parse() { Ok(n) => self.appui_long_ms = n, Err(_) => return false },
            "resolution_rendu" => match v.parse::<u32>() {
                Ok(n) if (600..=4000).contains(&n) => self.resolution_rendu = n,
                _ => return false,
            },
            "bibliotheque" => self.bibliotheque = PathBuf::from(v),
            "cache" => self.cache = PathBuf::from(v),
            "etat" => self.etat = PathBuf::from(v),
            "framebuffer" => self.framebuffer = v.into(),
            "tty" => self.tty = v.into(),
            "dossier_cle" => self.dossier_cle = v.into(),
            _ => return false,
        }
        true
    }
}
