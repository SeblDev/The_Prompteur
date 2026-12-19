//! Bibliothèque de setlists (dossiers de PDF) et import depuis une clé USB.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Morceau {
    pub titre: String,
    pub chemin: PathBuf,
    pub cle: Result<String, String>,
}

pub struct Setlist {
    pub nom: String,
    pub morceaux: Vec<Morceau>,
}

/// Clé de tri « naturelle » : « 2 - X » passe avant « 10 - Y ».
fn cle_tri(s: &str) -> String {
    let mut r = String::new();
    let mut chiffres = String::new();
    for c in s.to_lowercase().chars() {
        if c.is_ascii_digit() {
            chiffres.push(c);
        } else {
            if !chiffres.is_empty() {
                r.push_str(&format!("{:0>10}", chiffres));
                chiffres.clear();
            }
            r.push(c);
        }
    }
    if !chiffres.is_empty() {
        r.push_str(&format!("{:0>10}", chiffres));
    }
    r
}

/// « 03 - Mon titre » → « Mon titre » ; « 1979 » reste « 1979 ».
pub fn titre_propre(s: &str) -> String {
    let sans_num = s.trim_start_matches(|c: char| c.is_ascii_digit());
    if sans_num.len() != s.len() && sans_num.starts_with([' ', '-', '_', '.']) {
        let t = sans_num.trim_start_matches([' ', '-', '_', '.']);
        if !t.is_empty() {
            return t.replace('_', " ");
        }
    }
    s.replace('_', " ")
}

fn cache_ou_systeme(nom: &str) -> bool {
    nom.starts_with('.') || nom.starts_with('$') || nom == "System Volume Information"
}

fn entrees_triees(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = match fs::read_dir(dir) {
        Ok(rd) => rd
            .flatten()
            .filter(|e| !cache_ou_systeme(&e.file_name().to_string_lossy()))
            .map(|e| e.path())
            .collect(),
        Err(_) => vec![],
    };
    v.sort_by_key(|p| cle_tri(&p.file_name().unwrap_or_default().to_string_lossy()));
    v
}

fn pdfs(dir: &Path) -> Vec<PathBuf> {
    entrees_triees(dir)
        .into_iter()
        .filter(|p| {
            p.is_file()
                && p.extension().map(|e| e.eq_ignore_ascii_case("pdf")).unwrap_or(false)
        })
        .collect()
}

fn nom_de(p: &Path) -> String {
    titre_propre(&p.file_stem().unwrap_or_default().to_string_lossy())
}

/// PDF à la racine → setlist « Tous les morceaux » ; chaque sous-dossier → une setlist.
pub fn scanner(bib: &Path) -> Vec<Setlist> {
    let faire = |liste: Vec<PathBuf>| -> Vec<Morceau> {
        liste
            .into_iter()
            .map(|p| Morceau { titre: nom_de(&p), chemin: p, cle: Err("non calculée".into()) })
            .collect()
    };
    let mut res = Vec::new();
    let racine = pdfs(bib);
    if !racine.is_empty() {
        res.push(Setlist { nom: "Tous les morceaux".into(), morceaux: faire(racine) });
    }
    for d in entrees_triees(bib).into_iter().filter(|p| p.is_dir()) {
        let liste = pdfs(&d);
        if !liste.is_empty() {
            let nom = titre_propre(&d.file_name().unwrap_or_default().to_string_lossy());
            res.push(Setlist { nom, morceaux: faire(liste) });
        }
    }
    res
}

/// Si la clé contient un dossier PROMPTEUR (casse indifférente), on n'importe que lui.
fn source_dans(racine: &Path, dossier: &str) -> PathBuf {
    for p in entrees_triees(racine) {
        if p.is_dir() && p.file_name().unwrap_or_default().to_string_lossy().eq_ignore_ascii_case(dossier) {
            return p;
        }
    }
    racine.to_path_buf()
}

/// Copie les PDF (et prompteur.conf) dans la bibliothèque, qui est remplacée en entier.
pub fn importer_dossier(
    racine: &Path,
    dossier_cle: &str,
    bib: &Path,
    msg: &mut dyn FnMut(String, f32),
) -> Result<(usize, usize), String> {
    let src = source_dans(racine, dossier_cle);
    let sets = scanner(&src);
    let total: usize = sets.iter().map(|s| s.morceaux.len()).sum();
    if total == 0 {
        return Err(format!("Aucun PDF trouvé (dossier {dossier_cle} ?)"));
    }
    let tmp = bib.with_extension("nouvelle");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).map_err(|e| format!("création de {} : {e}", tmp.display()))?;
    let mut fait = 0;
    for s in &sets {
        for m in &s.morceaux {
            let rel = m.chemin.strip_prefix(&src).unwrap_or(&m.chemin);
            let dest = tmp.join(rel);
            if let Some(p) = dest.parent() {
                fs::create_dir_all(p).map_err(|e| e.to_string())?;
            }
            fait += 1;
            msg(format!("Copie {fait}/{total} : {}", m.titre), fait as f32 / total as f32);
            fs::copy(&m.chemin, &dest).map_err(|e| format!("copie de {} : {e}", m.titre))?;
        }
    }
    for conf in [src.join("prompteur.conf"), racine.join("prompteur.conf")] {
        if conf.is_file() {
            let _ = fs::copy(&conf, tmp.join("prompteur.conf"));
            break;
        }
    }
    let ancienne = bib.with_extension("ancienne");
    let _ = fs::remove_dir_all(&ancienne);
    if bib.exists() {
        fs::rename(bib, &ancienne).map_err(|e| format!("remplacement : {e}"))?;
    }
    fs::rename(&tmp, bib).map_err(|e| format!("remplacement : {e}"))?;
    let _ = fs::remove_dir_all(&ancienne);
    let _ = Command::new("sync").status();
    Ok((total, sets.len()))
}

// ---------------------------------------------------------------- clés USB

/// Disques USB présents (sda, sdb…). La carte SD du Pi est « mmcblk0 », jamais listée.
pub fn disques_usb() -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir("/sys/block")
        .map(|rd| {
            rd.flatten()
                .map(|e| e.file_name().to_string_lossy().to_string())
                .filter(|n| n.starts_with("sd"))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

pub fn partitions(disque: &str) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(format!("/sys/block/{disque}"))
        .map(|rd| {
            rd.flatten()
                .map(|e| e.file_name().to_string_lossy().to_string())
                .filter(|n| n.starts_with(disque))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    if v.is_empty() {
        v.push(disque.to_string());
    }
    v
}

fn montage_existant(part: &str) -> Option<PathBuf> {
    let m = fs::read_to_string("/proc/mounts").ok()?;
    let dev = format!("/dev/{part}");
    m.lines().find_map(|l| {
        let mut it = l.split(' ');
        (it.next()? == dev).then(|| PathBuf::from(it.next().unwrap_or("").replace("\\040", " ")))
    })
}

/// Monte la partition en lecture seule. Renvoie (point de montage, à démonter ensuite).
pub fn monter(part: &str) -> Result<(PathBuf, bool), String> {
    if let Some(p) = montage_existant(part) {
        return Ok((p, false));
    }
    let p = PathBuf::from("/run/prompteur-usb");
    let _ = fs::create_dir_all(&p);
    let st = Command::new("mount")
        .args(["-o", "ro", &format!("/dev/{part}")])
        .arg(&p)
        .status()
        .map_err(|e| e.to_string())?;
    if st.success() {
        Ok((p, true))
    } else {
        Err(format!("impossible de monter /dev/{part}"))
    }
}

pub fn demonter(p: &Path) {
    let _ = Command::new("umount").arg(p).status();
}
