//! Dessin en mémoire (canevas RGB), police bitmap embarquée et sortie framebuffer.

use std::fs::{File, OpenOptions};
use std::os::raw::{c_int, c_ulong};
use std::os::unix::fs::FileExt;
use std::os::unix::io::AsRawFd;
use std::path::PathBuf;

use crate::pdf::Image;

pub type Couleur = [u8; 3];

// ---------------------------------------------------------------- canevas

pub struct Canevas {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

impl Canevas {
    pub fn new(w: usize, h: usize) -> Self {
        Canevas { w, h, px: vec![0; w * h * 3] }
    }

    pub fn remplir(&mut self, c: Couleur) {
        for p in self.px.chunks_exact_mut(3) {
            p.copy_from_slice(&c);
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Couleur) {
        let x0 = x.max(0) as usize;
        let y0 = y.max(0) as usize;
        let x1 = ((x + w).max(0) as usize).min(self.w);
        let y1 = ((y + h).max(0) as usize).min(self.h);
        for yy in y0..y1 {
            for xx in x0..x1 {
                let i = (yy * self.w + xx) * 3;
                self.px[i..i + 3].copy_from_slice(&c);
            }
        }
    }

    /// Copie une image ; `inverser` produit du texte clair sur fond noir.
    pub fn image(&mut self, img: &Image, x: i32, y: i32, inverser: bool) {
        for iy in 0..img.h {
            let cy = y + iy as i32;
            if cy < 0 || cy >= self.h as i32 {
                continue;
            }
            for ix in 0..img.w {
                let cx = x + ix as i32;
                if cx < 0 || cx >= self.w as i32 {
                    continue;
                }
                let s = (iy * img.w + ix) * 3;
                let d = (cy as usize * self.w + cx as usize) * 3;
                for k in 0..3 {
                    let v = img.px[s + k];
                    self.px[d + k] = if inverser { 255 - v } else { v };
                }
            }
        }
    }
}

// ---------------------------------------------------------------- police

struct Glyphe {
    avance: i32,
    xoff: i32,
    w: usize,
    alpha: Vec<u8>,
}

pub struct Police {
    pub hauteur: i32,
    glyphes: Vec<Glyphe>,
}

impl Police {
    /// Format maison généré par outils/gen_font.py (Latin-1, codes 32 à 255).
    pub fn charger(d: &[u8]) -> Police {
        assert!(&d[0..4] == b"PFNT", "police invalide");
        let lh = u16::from_le_bytes([d[4], d[5]]) as usize;
        let mut pos = 8;
        let mut glyphes = Vec::with_capacity(224);
        for _ in 32..256 {
            let avance = d[pos] as i32;
            let xoff = d[pos + 1] as i8 as i32;
            let w = d[pos + 2] as usize;
            pos += 3;
            let alpha = d[pos..pos + w * lh].to_vec();
            pos += w * lh;
            glyphes.push(Glyphe { avance, xoff, w, alpha });
        }
        Police { hauteur: lh as i32, glyphes }
    }

    fn glyphe(&self, c: char) -> &Glyphe {
        let code = c as u32;
        let code = if (32..256).contains(&code) && !(127..160).contains(&code) {
            code
        } else {
            match c {
                '’' | '‘' => '\'' as u32,
                '“' | '”' => '"' as u32,
                '–' | '—' => '-' as u32,
                '…' => '.' as u32,
                'œ' => 'o' as u32,
                _ => '?' as u32,
            }
        };
        &self.glyphes[(code - 32) as usize]
    }

    pub fn largeur(&self, s: &str) -> i32 {
        s.chars().map(|c| self.glyphe(c).avance).sum()
    }

    pub fn tronquer(&self, s: &str, max: i32) -> String {
        if self.largeur(s) <= max {
            return s.to_string();
        }
        let mut r = String::new();
        let lp = self.largeur("...");
        for c in s.chars() {
            if self.largeur(&r) + self.glyphe(c).avance + lp > max {
                break;
            }
            r.push(c);
        }
        r.trim_end().to_string() + "..."
    }

    pub fn texte(&self, can: &mut Canevas, x: i32, y: i32, s: &str, c: Couleur) {
        let mut px = x;
        let lh = self.hauteur as usize;
        for ch in s.chars() {
            let g = self.glyphe(ch);
            for gy in 0..lh {
                let cy = y + gy as i32;
                if cy < 0 || cy >= can.h as i32 {
                    continue;
                }
                for gx in 0..g.w {
                    let a = g.alpha[gy * g.w + gx] as u32;
                    if a == 0 {
                        continue;
                    }
                    let cx = px + g.xoff + gx as i32;
                    if cx < 0 || cx >= can.w as i32 {
                        continue;
                    }
                    let i = (cy as usize * can.w + cx as usize) * 3;
                    for k in 0..3 {
                        let fond = can.px[i + k] as u32;
                        can.px[i + k] = ((c[k] as u32 * a + fond * (255 - a)) / 255) as u8;
                    }
                }
            }
            px += g.avance;
        }
    }

    pub fn texte_centre(&self, can: &mut Canevas, y: i32, s: &str, c: Couleur) {
        let s = self.tronquer(s, can.w as i32 - 40);
        let x = (can.w as i32 - self.largeur(&s)) / 2;
        self.texte(can, x, y, &s, c);
    }
}

// ---------------------------------------------------------------- sorties

extern "C" {
    fn ioctl(fd: c_int, requete: c_ulong, ...) -> c_int;
}

const FBIOGET_VSCREENINFO: c_ulong = 0x4600;
const FBIOGET_FSCREENINFO: c_ulong = 0x4602;
const KDSETMODE: c_ulong = 0x4B3A;
const KD_GRAPHICS: c_int = 1;

pub struct Framebuffer {
    fichier: File,
    fw: usize,
    fh: usize,
    octets: usize,
    pas: usize,
    canaux: [(u32, u32); 3], // (décalage, longueur) pour R, V, B
    rotation: u32,
    tampon: Vec<u8>,
    _tty: Option<File>,
}

impl Framebuffer {
    pub fn ouvrir(chemin: &str, tty: &str, rotation: Option<u32>) -> Result<Framebuffer, String> {
        let fichier = OpenOptions::new()
            .read(true)
            .write(true)
            .open(chemin)
            .map_err(|e| format!("impossible d'ouvrir {chemin} : {e}"))?;
        let fd = fichier.as_raw_fd();
        let mut var = [0u32; 40];
        let mut fix = [0u8; 128];
        // SAFETY : tampons plus grands que les structures du noyau.
        unsafe {
            if ioctl(fd, FBIOGET_VSCREENINFO, var.as_mut_ptr()) != 0 {
                return Err("FBIOGET_VSCREENINFO a échoué".into());
            }
            if ioctl(fd, FBIOGET_FSCREENINFO, fix.as_mut_ptr()) != 0 {
                return Err("FBIOGET_FSCREENINFO a échoué".into());
            }
        }
        let (fw, fh, bpp) = (var[0] as usize, var[1] as usize, var[6] as usize);
        let off = if cfg!(target_pointer_width = "64") { 48 } else { 44 };
        let mut pas = u32::from_le_bytes([fix[off], fix[off + 1], fix[off + 2], fix[off + 3]]) as usize;
        if pas == 0 {
            pas = fw * bpp / 8;
        }
        if bpp != 16 && bpp != 32 && bpp != 24 {
            return Err(format!("profondeur {bpp} bits non gérée"));
        }
        let canaux = [(var[8], var[9]), (var[11], var[12]), (var[14], var[15])];
        let rotation = rotation.unwrap_or(if fw > fh { 90 } else { 0 });
        // Passe la console en mode graphique : plus de curseur ni de texte par-dessus.
        let tty = OpenOptions::new().read(true).write(true).open(tty).ok();
        if let Some(t) = &tty {
            unsafe {
                ioctl(t.as_raw_fd(), KDSETMODE, KD_GRAPHICS);
            }
        }
        eprintln!("écran {fw}x{fh}, {bpp} bits, rotation {rotation}°");
        Ok(Framebuffer {
            fichier,
            fw,
            fh,
            octets: bpp / 8,
            pas,
            canaux,
            rotation,
            tampon: vec![0; pas * fh],
            _tty: tty,
        })
    }

    pub fn dims(&self) -> (usize, usize) {
        if self.rotation == 90 || self.rotation == 270 {
            (self.fh, self.fw)
        } else {
            (self.fw, self.fh)
        }
    }

    /// Copie le canevas vers l'écran. Optimisé pour les petits processeurs (Pi 1) :
    /// pas de test par pixel, simple pas d'avance dans le canevas selon la rotation.
    fn afficher(&mut self, c: &Canevas) {
        let (fw, fh) = (self.fw as isize, self.fh as isize);
        let cw = c.w as isize;
        let [(dr, lr), (dv, lv), (db, lb)] = self.canaux;
        let (sr, sv, sb) = (8 - lr.min(8), 8 - lv.min(8), 8 - lb.min(8));
        let oct = self.octets;
        for fy in 0..fh {
            // Pixel du canevas correspondant à (0, fy) et pas quand fx avance de 1.
            let (debut, pas) = match self.rotation {
                90 => ((fw - 1) * cw + fy, -cw),
                180 => ((fh - 1 - fy) * cw + fw - 1, -1),
                270 => (fh - 1 - fy, cw),
                _ => (fy * cw, 1),
            };
            let ligne = &mut self.tampon[fy as usize * self.pas..fy as usize * self.pas + fw as usize * oct];
            let mut ci = debut;
            for d in ligne.chunks_exact_mut(oct) {
                let s = ci as usize * 3;
                let v = ((c.px[s] as u32 >> sr) << dr)
                    | ((c.px[s + 1] as u32 >> sv) << dv)
                    | ((c.px[s + 2] as u32 >> sb) << db);
                d.copy_from_slice(&v.to_le_bytes()[..oct]);
                ci += pas;
            }
        }
        let _ = self.fichier.write_all_at(&self.tampon, 0);
    }
}

pub enum Sortie {
    Ecran(Framebuffer),
    /// Mode simulation : chaque affichage est enregistré en image PPM.
    Fichiers { dossier: PathBuf, n: usize, w: usize, h: usize },
}

impl Sortie {
    pub fn dims(&self) -> (usize, usize) {
        match self {
            Sortie::Ecran(f) => f.dims(),
            Sortie::Fichiers { w, h, .. } => (*w, *h),
        }
    }

    /// Rotation actuelle de l'écran (None en simulation).
    pub fn rotation(&self) -> Option<u32> {
        match self {
            Sortie::Ecran(f) => Some(f.rotation),
            Sortie::Fichiers { .. } => None,
        }
    }

    /// Retourne l'image de 180° (90 ↔ 270, 0 ↔ 180) : la taille utile ne change pas.
    pub fn retourner(&mut self) {
        if let Sortie::Ecran(f) = self {
            f.rotation = (f.rotation + 180) % 360;
            eprintln!("rotation {}°", f.rotation);
        }
    }

    pub fn afficher(&mut self, c: &Canevas) {
        match self {
            Sortie::Ecran(f) => f.afficher(c),
            Sortie::Fichiers { dossier, n, .. } => {
                *n += 1;
                let mut d = format!("P6\n{} {}\n255\n", c.w, c.h).into_bytes();
                d.extend_from_slice(&c.px);
                let _ = std::fs::write(dossier.join(format!("ecran-{:03}.ppm", n)), d);
            }
        }
    }
}
