//! Logique du prompteur : vues, actions du pédalier, dessin des écrans.

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use crate::bibliotheque::{self as bib, Morceau, Setlist};
use crate::config::Config;
use crate::ecran::{Canevas, Couleur, Police, Sortie};
use crate::entrees::Touche;
use crate::pdf::{Cache, Image, Parametres};

const ENTETE: i32 = 72;
const PIED: i32 = 56;
const LIGNE: i32 = 76;

const C_FOND_MENU: Couleur = [10, 12, 18];
const C_BARRE: Couleur = [22, 30, 44];
const C_TEXTE: Couleur = [240, 240, 240];
const C_GRIS: Couleur = [140, 148, 160];
const C_SEL: Couleur = [36, 96, 214];
const C_ACCENT: Couleur = [255, 176, 50];
const C_ERREUR: Couleur = [235, 90, 80];

static POLICE30: &[u8] = include_bytes!("../assets/police30.bin");
static POLICE46: &[u8] = include_bytes!("../assets/police46.bin");

pub enum Vue {
    Morceau,
    Morceaux { sel: usize },
    Setlists { sel: usize },
    Extinction,
    Message { titre: String, texte: String, jusqua: Instant, apres: Box<Vue> },
}

/// Tout ce qui sert à dessiner (séparé pour pouvoir afficher une progression
/// pendant que le cache travaille).
pub struct Affichage {
    sortie: Sortie,
    can: Canevas,
    p30: Police,
    p46: Police,
}

impl Affichage {
    fn montrer(&mut self) {
        self.sortie.afficher(&self.can);
    }

    fn progression(&mut self, titre: &str, detail: &str, frac: f32) {
        let (w, h) = (self.can.w as i32, self.can.h as i32);
        self.can.remplir(C_FOND_MENU);
        self.p46.texte_centre(&mut self.can, h / 2 - 110, titre, C_TEXTE);
        self.can.rect(60, h / 2 - 14, w - 120, 28, C_BARRE);
        let rempli = ((w - 124) as f32 * frac.clamp(0.0, 1.0)) as i32;
        self.can.rect(62, h / 2 - 12, rempli, 24, C_ACCENT);
        self.p30.texte_centre(&mut self.can, h / 2 + 40, detail, C_GRIS);
        self.montrer();
    }
}

/// Position verticale pour centrer une ligne de texte dans une bande.
fn cv(haut: i32, police: &Police) -> i32 {
    (haut - police.hauteur) / 2
}

pub struct App {
    pub cfg: Config,
    aff: Affichage,
    cache: Cache,
    params: Parametres,
    setlists: Vec<Setlist>,
    sl: usize,
    mi: usize,
    page: usize,
    pages: Vec<Image>,
    erreur: Option<String>,
    pub vue: Vue,
    pub fin: bool,
    /// Bouton 1 ou 3 maintenu : on fait défiler les titres sans charger les pages
    /// (trop lent sur un Pi 1) ; le morceau s'ouvre quand on relâche.
    defile: bool,
    simulation: bool,
}

impl App {
    pub fn nouveau(cfg: Config, sortie: Sortie, simulation: bool) -> App {
        let (w, h) = sortie.dims();
        let params = Parametres {
            resolution: cfg.resolution_rendu,
            recadrage: cfg.recadrage,
            largeur: cfg.ajustement_largeur,
            bw: w - 12,
            bh: (h as i32 - ENTETE - PIED - 12).max(100) as usize,
        };
        App {
            cache: Cache { dossier: cfg.cache.clone() },
            cfg,
            aff: Affichage {
                sortie,
                can: Canevas::new(w, h),
                p30: Police::charger(POLICE30),
                p46: Police::charger(POLICE46),
            },
            params,
            setlists: Vec::new(),
            sl: 0,
            mi: 0,
            page: 0,
            pages: Vec::new(),
            erreur: None,
            vue: Vue::Morceau,
            fin: false,
            defile: false,
            simulation,
        }
    }

    fn morceau(&self) -> Option<&Morceau> {
        self.setlists.get(self.sl)?.morceaux.get(self.mi)
    }

    fn nb_morceaux(&self) -> usize {
        self.setlists.get(self.sl).map(|s| s.morceaux.len()).unwrap_or(0)
    }

    // ------------------------------------------------------------ chargement

    /// Relit la bibliothèque et prépare (une fois pour toutes) le rendu de chaque PDF.
    pub fn recharger(&mut self, restaurer_etat: bool) {
        self.setlists = bib::scanner(&self.cfg.bibliotheque);
        let total: usize = self.setlists.iter().map(|s| s.morceaux.len()).sum();
        let mut garder = HashSet::new();
        let mut fait = 0;
        for s in 0..self.setlists.len() {
            for m in 0..self.setlists[s].morceaux.len() {
                fait += 1;
                let chemin = self.setlists[s].morceaux[m].chemin.clone();
                let titre = self.setlists[s].morceaux[m].titre.clone();
                let mut cle = self.cache.cle(&chemin, &self.params);
                if let Ok(c) = &cle {
                    garder.insert(c.clone());
                    if self.cache.nb_pret(c).is_none() {
                        let aff = &mut self.aff;
                        let r = self.cache.preparer(&chemin, c, &self.params, &mut |p, n| {
                            aff.progression(
                                &format!("Préparation {fait}/{total}"),
                                &format!("{titre} - page {p}/{n}"),
                                (fait - 1) as f32 / total as f32 + p as f32 / n as f32 / total as f32,
                            )
                        });
                        if let Err(e) = r {
                            eprintln!("{} : {e}", chemin.display());
                            cle = Err(e);
                        }
                    }
                }
                self.setlists[s].morceaux[m].cle = cle;
            }
        }
        if total > 0 {
            self.cache.nettoyer(&garder);
        }
        if restaurer_etat {
            self.restaurer_etat();
        }
        self.sl = self.sl.min(self.setlists.len().saturating_sub(1));
        self.mi = self.mi.min(self.nb_morceaux().saturating_sub(1));
        self.ouvrir_morceau();
    }

    fn ouvrir_morceau(&mut self) {
        self.defile = false;
        self.page = 0;
        self.pages.clear();
        self.erreur = None;
        let Some(m) = self.morceau() else { return };
        let (chemin, titre, cle) = (m.chemin.clone(), m.titre.clone(), m.cle.clone());
        match cle {
            Err(e) => self.erreur = Some(e),
            Ok(c) => {
                let aff = &mut self.aff;
                let r = self
                    .cache
                    .preparer(&chemin, &c, &self.params, &mut |p, n| {
                        aff.progression("Préparation", &format!("{titre} - page {p}/{n}"), p as f32 / n as f32)
                    })
                    .and_then(|n| self.cache.charger(&c, n));
                match r {
                    Ok(p) if !p.is_empty() => self.pages = p,
                    Ok(_) => self.erreur = Some("PDF sans page".into()),
                    Err(e) => self.erreur = Some(e),
                }
            }
        }
        self.sauver_etat();
    }

    fn sauver_etat(&self) {
        if let Some(p) = self.cfg.etat.parent() {
            let _ = fs::create_dir_all(p);
        }
        let Some(s) = self.setlists.get(self.sl) else { return };
        let _ = fs::write(&self.cfg.etat, format!("setlist={}\nmorceau={}\n", s.nom, self.mi));
    }

    fn restaurer_etat(&mut self) {
        let Ok(t) = fs::read_to_string(&self.cfg.etat) else { return };
        for l in t.lines() {
            if let Some(nom) = l.strip_prefix("setlist=") {
                if let Some(i) = self.setlists.iter().position(|s| s.nom == nom) {
                    self.sl = i;
                }
            } else if let Some(n) = l.strip_prefix("morceau=") {
                self.mi = n.parse().unwrap_or(0);
            }
        }
    }

    // ------------------------------------------------------------ import USB

    pub fn importer_cle(&mut self, disque: &str) {
        self.aff.progression("Clé USB détectée", "Lecture...", 0.0);
        let mut res = Err("Aucune partition lisible sur la clé".to_string());
        for part in bib::partitions(disque) {
            match bib::monter(&part) {
                Ok((p, a_demonter)) => {
                    res = self.importer_depuis(&p);
                    if a_demonter {
                        bib::demonter(&p);
                    }
                    if res.is_ok() {
                        break;
                    }
                }
                Err(e) => res = Err(e),
            }
        }
        self.fin_import(res, true);
    }

    pub fn importer_dossier(&mut self, p: &Path) {
        let r = self.importer_depuis(p);
        self.fin_import(r, false);
    }

    fn importer_depuis(&mut self, p: &Path) -> Result<(usize, usize), String> {
        let aff = &mut self.aff;
        bib::importer_dossier(p, &self.cfg.dossier_cle, &self.cfg.bibliotheque, &mut |m, f| {
            aff.progression("Import de la clé USB", &m, f)
        })
    }

    fn fin_import(&mut self, r: Result<(usize, usize), String>, cle: bool) {
        self.vue = match r {
            Ok((n, s)) => {
                let conf = self.cfg.bibliotheque.join("prompteur.conf");
                self.cfg.appliquer_fichier(&conf);
                self.params.recadrage = self.cfg.recadrage;
                self.params.resolution = self.cfg.resolution_rendu;
                self.params.largeur = self.cfg.ajustement_largeur;
                self.sl = 0;
                self.mi = 0;
                self.recharger(false);
                Vue::Message {
                    titre: "Import terminé".into(),
                    texte: format!(
                        "{n} morceau(x), {s} setlist(s)\n{}",
                        if cle { "Tu peux retirer la clé." } else { "" }
                    ),
                    jusqua: Instant::now() + Duration::from_secs(5),
                    apres: Box::new(Vue::Setlists { sel: 0 }),
                }
            }
            Err(e) => Vue::Message {
                titre: "Import impossible".into(),
                texte: e,
                jusqua: Instant::now() + Duration::from_secs(8),
                apres: Box::new(Vue::Morceau),
            },
        };
    }

    // ------------------------------------------------------------ actions

    /// Le bouton a-t-il une fonction « appui long » dans la vue actuelle ?
    pub fn a_long(&self, t: Touche) -> bool {
        match self.vue {
            Vue::Morceau => matches!(t, Touche::B1 | Touche::B2 | Touche::B3),
            Vue::Morceaux { .. } | Vue::Setlists { .. } => t == Touche::B2,
            _ => false,
        }
    }

    /// Maintenir le bouton fait défiler la liste (bouton 1 : monter, bouton 3 : descendre).
    pub fn repetable(&self, t: Touche) -> bool {
        matches!(self.vue, Vue::Morceaux { .. } | Vue::Setlists { .. }) && matches!(t, Touche::B1 | Touche::B3)
    }

    /// Après l'appui long, garder le bouton enfoncé continue de changer de morceau.
    pub fn long_repetable(&self, t: Touche) -> bool {
        matches!(self.vue, Vue::Morceau) && matches!(t, Touche::B1 | Touche::B3)
    }

    /// Bouton relâché : fin du défilement des morceaux, on ouvre celui qui est affiché.
    pub fn relache(&mut self, _t: Touche) -> bool {
        if self.defile {
            self.ouvrir_morceau();
            return true;
        }
        false
    }

    /// Passe au morceau `mi` pendant un défilement : seul le titre est affiché.
    fn defiler_vers(&mut self, mi: usize) {
        self.mi = mi;
        self.page = 0;
        self.pages.clear();
        self.erreur = None;
        self.defile = true;
    }

    pub fn tick(&mut self, now: Instant) -> bool {
        if let Vue::Message { jusqua, .. } = &self.vue {
            if *jusqua <= now {
                if let Vue::Message { apres, .. } = std::mem::replace(&mut self.vue, Vue::Morceau) {
                    self.vue = *apres;
                }
                return true;
            }
        }
        false
    }

    pub fn action(&mut self, t: Touche, long: bool) {
        if t == Touche::Rotation {
            // Retourne l'écran de 180° : même taille, donc le cache reste valable.
            self.aff.sortie.retourner();
            if let Some(r) = self.aff.sortie.rotation() {
                let f = self.cfg.etat.with_file_name("rotation");
                if let Some(p) = f.parent() {
                    let _ = fs::create_dir_all(p);
                }
                let _ = fs::write(f, format!("{r}\n"));
                let _ = Command::new("sync").status();
            }
            return;
        }
        let vue = std::mem::replace(&mut self.vue, Vue::Morceau);
        self.vue = match vue {
            Vue::Message { apres, .. } => *apres,
            Vue::Morceau => self.action_morceau(t, long),
            Vue::Morceaux { sel } => self.action_morceaux(sel, t, long),
            Vue::Setlists { sel } => self.action_setlists(sel, t, long),
            Vue::Extinction => {
                if t == Touche::B2 {
                    self.eteindre()
                } else {
                    Vue::Morceaux { sel: self.mi }
                }
            }
        };
    }

    fn action_morceau(&mut self, t: Touche, long: bool) -> Vue {
        let nb = self.nb_morceaux();
        match (t, long) {
            // Bouton 3 : page suivante ; sur la dernière page, morceau suivant.
            (Touche::B3, false) => {
                if self.page + 1 < self.pages.len() {
                    self.page += 1;
                } else if self.mi + 1 < nb {
                    self.mi += 1;
                    self.ouvrir_morceau();
                }
            }
            // Bouton 1 : page précédente ; sur la 1re page, morceau précédent (sa 1re page).
            (Touche::B1, false) => {
                if self.page > 0 {
                    self.page -= 1;
                } else if self.mi > 0 {
                    self.mi -= 1;
                    self.ouvrir_morceau();
                }
            }
            // Maintenus : défilement des morceaux, ouverture au relâchement.
            (Touche::B3, true) => {
                if self.mi + 1 < nb {
                    self.defiler_vers(self.mi + 1);
                }
            }
            (Touche::B1, true) => {
                if self.mi > 0 {
                    self.defiler_vers(self.mi - 1);
                } else if !self.defile {
                    self.page = 0; // déjà au 1er morceau : retour à son début
                }
            }
            (Touche::B2, true) | (Touche::Liste, _) => return Vue::Morceaux { sel: self.mi },
            (Touche::B2, false) | (Touche::Rotation, _) => {}
        }
        Vue::Morceau
    }

    fn action_morceaux(&mut self, sel: usize, t: Touche, long: bool) -> Vue {
        let nb = self.nb_morceaux();
        let n = nb + 2; // + « changer de setlist » + « éteindre »
        match (t, long) {
            (Touche::B1, _) => Vue::Morceaux { sel: (sel + n - 1) % n },
            (Touche::B3, _) => Vue::Morceaux { sel: (sel + 1) % n },
            (Touche::B2, false) => {
                if sel < nb {
                    self.mi = sel;
                    self.ouvrir_morceau();
                    Vue::Morceau
                } else if sel == nb {
                    Vue::Setlists { sel: self.sl }
                } else {
                    Vue::Extinction
                }
            }
            // Bouton 2 maintenu ou Échap : retour au morceau en cours.
            _ => Vue::Morceau,
        }
    }

    fn action_setlists(&mut self, sel: usize, t: Touche, long: bool) -> Vue {
        let n = self.setlists.len();
        if n == 0 {
            return Vue::Morceaux { sel: 0 };
        }
        match (t, long) {
            (Touche::B1, _) => Vue::Setlists { sel: (sel + n - 1) % n },
            (Touche::B3, _) => Vue::Setlists { sel: (sel + 1) % n },
            (Touche::B2, false) => {
                self.sl = sel.min(n - 1);
                self.mi = 0;
                self.ouvrir_morceau();
                Vue::Morceaux { sel: 0 }
            }
            // Bouton 2 maintenu ou Échap : retour à la liste des morceaux.
            _ => Vue::Morceaux { sel: self.mi },
        }
    }

    fn eteindre(&mut self) -> Vue {
        if self.simulation {
            self.fin = true;
        } else {
            let _ = Command::new("systemctl").arg("poweroff").status();
        }
        Vue::Message {
            titre: "Extinction...".into(),
            texte: "Attends que la LED verte du Pi\ns'arrête avant de couper le courant.".into(),
            jusqua: Instant::now() + Duration::from_secs(3600),
            apres: Box::new(Vue::Morceau),
        }
    }

    // ------------------------------------------------------------ dessin

    pub fn dessiner(&mut self) {
        match &self.vue {
            Vue::Morceau => self.dessiner_morceau(),
            Vue::Morceaux { sel } => self.dessiner_morceaux(*sel),
            Vue::Setlists { sel } => self.dessiner_setlists(*sel),
            Vue::Extinction => {
                let a = &mut self.aff;
                let h = a.can.h as i32;
                a.can.remplir(C_FOND_MENU);
                a.p46.texte_centre(&mut a.can, h / 2 - 100, "Éteindre le prompteur ?", C_TEXTE);
                a.p30.texte_centre(&mut a.can, h / 2, "Bouton 2 : éteindre", C_ACCENT);
                a.p30.texte_centre(&mut a.can, h / 2 + 50, "Autre bouton : annuler", C_GRIS);
            }
            Vue::Message { titre, texte, .. } => {
                let a = &mut self.aff;
                let h = a.can.h as i32;
                a.can.remplir(C_FOND_MENU);
                a.p46.texte_centre(&mut a.can, h / 2 - 100, titre, C_TEXTE);
                for (i, l) in texte.lines().enumerate() {
                    a.p30.texte_centre(&mut a.can, h / 2 + i as i32 * 46, l, C_GRIS);
                }
            }
        }
        self.aff.montrer();
    }

    fn pied(&mut self, gauche: &str, texte: &str, couleur: Couleur) {
        let a = &mut self.aff;
        let (w, h) = (a.can.w as i32, a.can.h as i32);
        a.can.rect(0, h - PIED, w, PIED, C_BARRE);
        let y = h - PIED + cv(PIED, &a.p30);
        let lg = if gauche.is_empty() { 0 } else { a.p30.largeur(gauche) + 24 };
        a.p30.texte(&mut a.can, 16, y, gauche, C_GRIS);
        let t = a.p30.tronquer(texte, w - 32 - lg);
        a.p30.texte(&mut a.can, 16 + lg, y, &t, couleur);
    }

    fn dessiner_morceau(&mut self) {
        let inversion = self.cfg.inversion;
        let nb = self.nb_morceaux();
        if nb == 0 {
            let a = &mut self.aff;
            let h = a.can.h as i32;
            a.can.remplir(C_FOND_MENU);
            a.p46.texte_centre(&mut a.can, h / 2 - 160, "Aucun morceau", C_TEXTE);
            let lignes = [
                "Branche une clé USB contenant",
                "un dossier PROMPTEUR :",
                "un sous-dossier par setlist,",
                "un PDF par morceau",
                "(01 - Titre.pdf, 02 - ...).",
            ];
            for (i, l) in lignes.iter().enumerate() {
                a.p30.texte_centre(&mut a.can, h / 2 - 60 + i as i32 * 46, l, C_GRIS);
            }
            return;
        }
        let titre = self.morceau().map(|m| m.titre.clone()).unwrap_or_default();
        if self.defile {
            let pos = format!("Morceau {}/{}", self.mi + 1, nb);
            let a = &mut self.aff;
            let (w, h) = (a.can.w as i32, a.can.h as i32);
            a.can.remplir(C_FOND_MENU);
            a.p30.texte_centre(&mut a.can, h / 2 - 110, &pos, C_GRIS);
            let t = a.p46.tronquer(&titre, w - 40);
            a.p46.texte_centre(&mut a.can, h / 2 - 40, &t, C_ACCENT);
            a.p30.texte_centre(&mut a.can, h / 2 + 60, "Relâche pour ouvrir", C_GRIS);
            return;
        }
        let suivant = match self.setlists[self.sl].morceaux.get(self.mi + 1) {
            Some(m) => format!("Suivant : {}", m.titre),
            None => "Fin de la setlist".into(),
        };
        let np = self.pages.len().max(1);
        let a = &mut self.aff;
        let w = a.can.w as i32;
        a.can.remplir(if inversion { [0, 0, 0] } else { [255, 255, 255] });

        // En-tête : titre + page (orange tant qu'il reste des pages à venir).
        a.can.rect(0, 0, w, ENTETE, C_BARRE);
        let ind = format!("{}/{}", self.page + 1, np);
        let ci = if self.page + 1 < np { C_ACCENT } else { C_GRIS };
        let li = a.p30.largeur(&ind);
        a.p30.texte(&mut a.can, w - 16 - li, cv(ENTETE, &a.p30), &ind, ci);
        let t = a.p46.tronquer(&titre, w - 48 - li);
        a.p46.texte(&mut a.can, 16, cv(ENTETE, &a.p46), &t, C_TEXTE);

        // Contenu.
        if let Some(e) = &self.erreur {
            let c = if inversion { C_ERREUR } else { [180, 30, 20] };
            a.p46.texte_centre(&mut a.can, 300, "PDF illisible", c);
            a.p30.texte_centre(&mut a.can, 380, e, c);
        } else if let Some(img) = self.pages.get(self.page) {
            a.can.image(img, (w - img.w as i32) / 2, ENTETE + 6, inversion);
        }
        if self.page + 1 < np {
            // Petit repère « il y a une suite » en bas à droite.
            let h = a.can.h as i32;
            a.can.rect(w - 28, h - PIED - 46, 16, 36, C_ACCENT);
        }

        let gauche = format!("{}/{}", self.mi + 1, nb);
        let s = if self.cfg.afficher_suivant { suivant } else { String::new() };
        self.pied(&gauche, &s, C_TEXTE);
    }

    fn liste(&mut self, entete: &str, droite: &str, elements: &[(String, Couleur)], sel: usize) {
        let a = &mut self.aff;
        let (w, h) = (a.can.w as i32, a.can.h as i32);
        a.can.remplir(C_FOND_MENU);
        a.can.rect(0, 0, w, ENTETE, C_BARRE);
        let ld = a.p30.largeur(droite);
        a.p30.texte(&mut a.can, w - 16 - ld, cv(ENTETE, &a.p30), droite, C_GRIS);
        let e = a.p30.tronquer(entete, w - 48 - ld);
        a.p30.texte(&mut a.can, 16, cv(ENTETE, &a.p30), &e, C_TEXTE);

        let n = elements.len();
        let visibles = (((h - ENTETE - PIED - 8) / LIGNE) as usize).max(1);
        let haut = if n <= visibles { 0 } else { sel.saturating_sub(visibles / 2).min(n - visibles) };
        for (k, (texte, couleur)) in elements.iter().enumerate().skip(haut).take(visibles) {
            let y = ENTETE + 6 + (k - haut) as i32 * LIGNE;
            let c = if k == sel {
                a.can.rect(0, y, w, LIGNE - 6, C_SEL);
                C_TEXTE
            } else {
                *couleur
            };
            let t = a.p46.tronquer(texte, w - 40);
            a.p46.texte(&mut a.can, 20, y + cv(LIGNE - 6, &a.p46), &t, c);
        }
        if haut > 0 {
            a.can.rect(w - 10, ENTETE + 6, 6, 40, C_GRIS);
        }
        if haut + visibles < n {
            a.can.rect(w - 10, h - PIED - 48, 6, 40, C_GRIS);
        }
        self.pied("", "1/3 : choisir · 2 : ouvrir · 2 long : retour", C_GRIS);
    }

    fn dessiner_morceaux(&mut self, sel: usize) {
        let (nom, mut el) = match self.setlists.get(self.sl) {
            Some(s) => (
                s.nom.clone(),
                s.morceaux
                    .iter()
                    .enumerate()
                    .map(|(i, m)| {
                        let c = if i == self.mi { C_ACCENT } else { C_TEXTE };
                        (format!("{:>2}. {}", i + 1, m.titre), c)
                    })
                    .collect::<Vec<_>>(),
            ),
            None => ("(vide)".into(), vec![]),
        };
        let nb = el.len();
        el.push(("[ Changer de setlist ]".into(), C_GRIS));
        el.push(("[ Éteindre le prompteur ]".into(), C_GRIS));
        self.liste(&format!("Setlist : {nom}"), &format!("{nb} morceaux"), &el, sel);
    }

    fn dessiner_setlists(&mut self, sel: usize) {
        let el: Vec<(String, Couleur)> = self
            .setlists
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let c = if i == self.sl { C_ACCENT } else { C_TEXTE };
                (format!("{} ({})", s.nom, s.morceaux.len()), c)
            })
            .collect();
        let n = el.len();
        self.liste("Choisir une setlist", &format!("{n} setlists"), &el, sel);
    }
}
