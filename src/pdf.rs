//! Rendu des PDF (via pdftoppm de poppler-utils), recadrage, mise à l'échelle et cache.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone)]
pub struct Image {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>, // RGB
}

const FNV0: u64 = 0xcbf2_9ce4_8422_2325;

fn fnv64(data: &[u8], mut h: u64) -> u64 {
    for b in data {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

pub fn nb_pages(pdf: &Path) -> Result<usize, String> {
    let out = Command::new("pdfinfo")
        .arg(pdf)
        .output()
        .map_err(|e| format!("pdfinfo introuvable ({e}) : installer poppler-utils"))?;
    let txt = String::from_utf8_lossy(&out.stdout);
    for l in txt.lines() {
        if let Some(r) = l.strip_prefix("Pages:") {
            return r.trim().parse().map_err(|_| "nombre de pages illisible".to_string());
        }
    }
    eprintln!("{} : {}", pdf.display(), String::from_utf8_lossy(&out.stderr).trim());
    Err("Fichier endommagé ou pas un vrai PDF".into())
}

pub fn rendre_page(pdf: &Path, n: usize, resolution: u32, prefixe: &Path) -> Result<Image, String> {
    let n = n.to_string();
    let st = Command::new("pdftoppm")
        .args(["-f", &n, "-l", &n, "-singlefile", "-scale-to", &resolution.to_string()])
        .arg(pdf)
        .arg(prefixe)
        .status()
        .map_err(|e| format!("pdftoppm introuvable ({e}) : installer poppler-utils"))?;
    if !st.success() {
        return Err(format!("pdftoppm a échoué sur la page {n}"));
    }
    let fichier = prefixe.with_extension("ppm");
    let data = fs::read(&fichier).map_err(|e| format!("rendu introuvable : {e}"))?;
    let _ = fs::remove_file(&fichier);
    lire_ppm(&data)
}

fn lire_ppm(d: &[u8]) -> Result<Image, String> {
    let mut pos = 0;
    let mut jetons = Vec::new();
    while jetons.len() < 4 {
        while pos < d.len() && (d[pos].is_ascii_whitespace() || d[pos] == b'#') {
            if d[pos] == b'#' {
                while pos < d.len() && d[pos] != b'\n' {
                    pos += 1;
                }
            } else {
                pos += 1;
            }
        }
        let debut = pos;
        while pos < d.len() && !d[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if debut == pos {
            return Err("PPM tronqué".into());
        }
        jetons.push(String::from_utf8_lossy(&d[debut..pos]).to_string());
    }
    pos += 1;
    let num = |s: &str| s.parse::<usize>().map_err(|_| "en-tête PPM invalide".to_string());
    if jetons[0] != "P6" || num(&jetons[3])? != 255 {
        return Err("format PPM inattendu".into());
    }
    let (w, h) = (num(&jetons[1])?, num(&jetons[2])?);
    let px = d.get(pos..pos + w * h * 3).ok_or("PPM incomplet")?.to_vec();
    Ok(Image { w, h, px })
}

fn ligne_vide(img: &Image, y: usize) -> bool {
    img.px[y * img.w * 3..(y + 1) * img.w * 3]
        .chunks_exact(3)
        .all(|p| p[0] as u32 + p[1] as u32 + p[2] as u32 >= 3 * 225)
}

/// Découpe une image haute en écrans de hauteur `bh`, en coupant dans un blanc entre deux lignes.
pub fn decouper(img: &Image, bh: usize) -> Vec<Image> {
    let mut res = Vec::new();
    let mut y = 0;
    while y < img.h {
        let fin = if img.h - y <= bh {
            img.h
        } else {
            // Cherche le plus grand blanc dans le dernier tiers de l'écran : on coupe
            // entre deux couplets plutôt qu'entre une ligne d'accords et ses paroles.
            let (mut meilleur, mut taille, mut debut) = (y + bh, 0, None);
            for c in y + bh * 2 / 3..=y + bh {
                if ligne_vide(img, c) {
                    let d = *debut.get_or_insert(c);
                    if c + 1 - d >= taille {
                        taille = c + 1 - d;
                        meilleur = d;
                    }
                } else {
                    debut = None;
                }
            }
            meilleur
        };
        let fin = fin.max(y + 1);
        if (y..fin).any(|r| !ligne_vide(img, r)) {
            res.push(Image { w: img.w, h: fin - y, px: img.px[y * img.w * 3..fin * img.w * 3].to_vec() });
        }
        y = fin;
        while y < img.h && ligne_vide(img, y) {
            y += 1;
        }
    }
    if res.is_empty() {
        res.push(img.clone());
    }
    res
}

/// Supprime les marges blanches autour du contenu.
pub fn recadrer(img: &Image) -> Image {
    let (mut x0, mut y0, mut x1, mut y1) = (img.w, img.h, 0usize, 0usize);
    for y in 0..img.h {
        for x in 0..img.w {
            let i = (y * img.w + x) * 3;
            let s = img.px[i] as u32 + img.px[i + 1] as u32 + img.px[i + 2] as u32;
            if s < 3 * 225 {
                x0 = x0.min(x);
                x1 = x1.max(x);
                y0 = y0.min(y);
                y1 = y1.max(y);
            }
        }
    }
    if x1 < x0 || y1 < y0 {
        return img.clone(); // page blanche
    }
    let marge = (img.w / 80).max(4);
    let x0 = x0.saturating_sub(marge);
    let y0 = y0.saturating_sub(marge);
    let x1 = (x1 + marge).min(img.w - 1);
    let y1 = (y1 + marge).min(img.h - 1);
    let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
    let mut px = Vec::with_capacity(w * h * 3);
    for y in y0..=y1 {
        let i = (y * img.w + x0) * 3;
        px.extend_from_slice(&img.px[i..i + w * 3]);
    }
    Image { w, h, px }
}

/// Mise à l'échelle (moyenne de zone) pour tenir dans bw × bh.
pub fn ajuster(img: &Image, bw: usize, bh: usize) -> Image {
    let ech = (bw as f64 / img.w as f64).min(bh as f64 / img.h as f64).min(2.0);
    let dw = ((img.w as f64 * ech).round() as usize).max(1);
    let dh = ((img.h as f64 * ech).round() as usize).max(1);
    let plage = |d: usize, n: usize| {
        let a = (d as f64 / ech) as usize;
        let b = (((d + 1) as f64) / ech).ceil() as usize;
        (a.min(n - 1), b.min(n).max(a.min(n - 1) + 1))
    };
    let xs: Vec<(usize, usize)> = (0..dw).map(|x| plage(x, img.w)).collect();
    let mut px = vec![0u8; dw * dh * 3];
    for dy in 0..dh {
        let (ya, yb) = plage(dy, img.h);
        for (dx, &(xa, xb)) in xs.iter().enumerate() {
            let mut s = [0u32; 3];
            for y in ya..yb {
                let ligne = y * img.w;
                for x in xa..xb {
                    let i = (ligne + x) * 3;
                    s[0] += img.px[i] as u32;
                    s[1] += img.px[i + 1] as u32;
                    s[2] += img.px[i + 2] as u32;
                }
            }
            let n = ((yb - ya) * (xb - xa)) as u32;
            let d = (dy * dw + dx) * 3;
            for k in 0..3 {
                px[d + k] = (s[k] / n) as u8;
            }
        }
    }
    Image { w: dw, h: dh, px }
}

fn sauver(img: &Image, chemin: &Path) -> Result<(), String> {
    let mut d = b"PRGB".to_vec();
    d.extend_from_slice(&(img.w as u32).to_le_bytes());
    d.extend_from_slice(&(img.h as u32).to_le_bytes());
    d.extend_from_slice(&img.px);
    fs::write(chemin, d).map_err(|e| format!("écriture du cache : {e}"))
}

fn charger_image(chemin: &Path) -> Result<Image, String> {
    let d = fs::read(chemin).map_err(|e| format!("lecture du cache : {e}"))?;
    if d.len() < 12 || &d[0..4] != b"PRGB" {
        return Err("cache corrompu".into());
    }
    let w = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
    let h = u32::from_le_bytes([d[8], d[9], d[10], d[11]]) as usize;
    let px = d.get(12..12 + w * h * 3).ok_or("cache tronqué")?.to_vec();
    Ok(Image { w, h, px })
}

pub struct Parametres {
    pub resolution: u32,
    pub recadrage: bool,
    /// Ajuste à la largeur et découpe la page en plusieurs écrans.
    pub largeur: bool,
    pub bw: usize,
    pub bh: usize,
}

impl Parametres {
    fn signature(&self) -> String {
        format!("v2|{}|{}|{}|{}x{}", self.resolution, self.recadrage, self.largeur, self.bw, self.bh)
    }
}

/// Pages déjà rendues, rangées par empreinte du contenu du PDF et des réglages.
pub struct Cache {
    pub dossier: PathBuf,
}

impl Cache {
    pub fn cle(&self, pdf: &Path, p: &Parametres) -> Result<String, String> {
        let d = fs::read(pdf).map_err(|e| format!("lecture de {} : {e}", pdf.display()))?;
        Ok(format!("{:016x}", fnv64(p.signature().as_bytes(), fnv64(&d, FNV0))))
    }

    pub fn nb_pret(&self, cle: &str) -> Option<usize> {
        fs::read_to_string(self.dossier.join(cle).join("nb")).ok()?.trim().parse().ok()
    }

    pub fn preparer(
        &self,
        pdf: &Path,
        cle: &str,
        p: &Parametres,
        progression: &mut dyn FnMut(usize, usize),
    ) -> Result<usize, String> {
        if let Some(n) = self.nb_pret(cle) {
            return Ok(n);
        }
        let dir = self.dossier.join(cle);
        fs::create_dir_all(&dir).map_err(|e| format!("cache : {e}"))?;
        let n = nb_pages(pdf)?;
        let mut vues = 0;
        for i in 1..=n {
            progression(i, n);
            let img = rendre_page(pdf, i, p.resolution, &dir.join("tmp"))?;
            let img = if p.recadrage { recadrer(&img) } else { img };
            let ecrans = if p.largeur {
                decouper(&ajuster(&img, p.bw, usize::MAX / 4), p.bh)
            } else {
                vec![ajuster(&img, p.bw, p.bh)]
            };
            for e in ecrans {
                vues += 1;
                sauver(&e, &dir.join(format!("p{vues}.rgb")))?;
            }
        }
        // Écrit en dernier : sert de marqueur « rendu complet ».
        fs::write(dir.join("nb"), vues.to_string()).map_err(|e| format!("cache : {e}"))?;
        Ok(vues)
    }

    pub fn charger(&self, cle: &str, n: usize) -> Result<Vec<Image>, String> {
        (1..=n).map(|i| charger_image(&self.dossier.join(cle).join(format!("p{i}.rgb")))).collect()
    }

    /// Efface les rendus qui ne correspondent plus à aucun morceau.
    pub fn nettoyer(&self, garder: &HashSet<String>) {
        if let Ok(rd) = fs::read_dir(&self.dossier) {
            for e in rd.flatten() {
                let nom = e.file_name().to_string_lossy().to_string();
                if !garder.contains(&nom) {
                    let _ = fs::remove_dir_all(e.path());
                }
            }
        }
    }
}
