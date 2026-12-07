//! - Grafiche del tema: esporta PADD_ASSETS, la cartella da cui le macro `asset_bytes!` e
//!   `asset_str!` (src/theme.rs) includono i file. In PADD è `assets/`; con la feature `padd77` è
//!   una copia di `assets/` in OUT_DIR in cui i file di `assets/padd77/` prendono il posto di quelli
//!   con lo stesso percorso (più i file che esistono solo in PADD 77, con un ripiego finché mancano).
//! - Solo per Windows:
//!   - incorpora l'icona (assets/icons/paddws.ico, in PADD 77 assets/padd77/icons/paddws.ico se
//!     c'è) nell'eseguibile;
//!   - esporta i simboli che chiedono ai driver NVIDIA (Optimus) e AMD (PowerXpress) di usare la
//!     GPU dedicata sui portatili ibridi.

use std::path::{Path, PathBuf};

/// File che esistono solo in PADD 77, con il file di PADD (percorso dalla radice del repository)
/// da usare finché in `assets/padd77/` non ci sono.
const PADD77_FALLBACK: [(&str, &str); 5] = [
    ("story/intro_city.png", "assets/story/intro_glass.png"),
    ("story/intro_arena.png", "assets/story/intro_glass.png"),
    ("icons/icon_16.rgba", "rust/game/icon/icon_16.rgba"),
    ("icons/icon_32.rgba", "rust/game/icon/icon_32.rgba"),
    ("icons/icon_64.rgba", "rust/game/icon/icon_64.rgba"),
];

/// Percorso con le barre in avanti e senza il prefisso `\\?\` di Windows (per concat! e .rc).
fn plain(path: &Path) -> String {
    path.to_string_lossy().trim_start_matches(r"\\?\").replace('\\', "/")
}

/// Tutti i file sotto `dir`, come percorsi relativi, saltando la cartella `skip` (relativa a `dir`).
fn files(dir: &Path, rel: &Path, skip: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir.join(rel)) else { return };
    for entry in entries.flatten() {
        let r = rel.join(entry.file_name());
        if r == skip {
            continue;
        }
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            files(dir, &r, skip, out);
        } else {
            out.push(r);
        }
    }
}

/// Copia `from` in `to` solo se il contenuto è diverso (le cartelle mancanti si creano).
fn copy_if_changed(from: &Path, to: &Path) {
    let data = std::fs::read(from).unwrap_or_else(|e| panic!("{}: {e}", from.display()));
    if std::fs::read(to).ok().as_deref() != Some(&data[..]) {
        std::fs::create_dir_all(to.parent().expect("cartella")).expect("cartella delle grafiche");
        std::fs::write(to, &data).expect("copia di una grafica");
    }
}

/// L'albero delle grafiche di PADD 77 in `out`: `assets/` con i file di `assets/padd77/` al loro
/// posto, quelli solo di PADD 77 e i ripieghi.
fn padd77_assets(root: &Path, out: &Path) {
    let assets = root.join("assets");
    let theme = assets.join("padd77");
    let mut base = Vec::new();
    files(&assets, Path::new(""), Path::new("padd77"), &mut base);
    let mut own = Vec::new();
    files(&theme, Path::new(""), Path::new(""), &mut own);
    for rel in &base {
        let from = if theme.join(rel).is_file() { theme.join(rel) } else { assets.join(rel) };
        copy_if_changed(&from, &out.join(rel));
    }
    for rel in own.iter().filter(|r| !assets.join(r).is_file()) {
        copy_if_changed(&theme.join(rel), &out.join(rel));
    }
    for (rel, fallback) in PADD77_FALLBACK {
        if !theme.join(rel).is_file() {
            copy_if_changed(&root.join(fallback), &out.join(rel));
        }
    }
}

fn main() {
    let dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let root = dir.join("../..").canonicalize().expect("radice del repository");
    let padd77 = std::env::var_os("CARGO_FEATURE_PADD77").is_some();

    let assets = if padd77 {
        let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("assets");
        padd77_assets(&root, &out);
        // cartelle intere: cargo guarda tutti i file che contengono
        println!("cargo:rerun-if-changed=../../assets");
        println!("cargo:rerun-if-changed=icon");
        out
    } else {
        root.join("assets")
    };
    println!("cargo:rustc-env=PADD_ASSETS={}", plain(&assets));

    let target = std::env::var("TARGET").unwrap_or_default();
    if !target.contains("windows") {
        return;
    }

    // risorsa con l'icona: il file .rc va generato con il percorso assoluto dell'.ico
    let theme_ico = root.join("assets/padd77/icons/paddws.ico");
    let ico = if padd77 && theme_ico.is_file() { theme_ico } else { root.join("assets/icons/paddws.ico") };
    let ico = plain(&ico.canonicalize().expect("assets/icons/paddws.ico"));
    let rc = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("paddws.rc");
    std::fs::write(&rc, format!("1 ICON \"{ico}\"\n")).expect("scrittura del file .rc");
    embed_resource::compile(&rc, embed_resource::NONE)
        .manifest_optional()
        .expect("compilazione dell'icona");
    // (con la feature anche assets/padd77/icons: è dentro ../../assets, già guardata)
    println!("cargo:rerun-if-changed=../../assets/icons/paddws.ico");

    if target.contains("msvc") {
        println!("cargo:rustc-link-arg-bins=/EXPORT:NvOptimusEnablement");
        println!("cargo:rustc-link-arg-bins=/EXPORT:AmdPowerXpressRequestHighPerformance");
    } else {
        // linker GNU: le esportazioni si dichiarano con un file .def
        println!("cargo:rustc-link-arg-bins={}/gpu_exports.def", dir.display());
        println!("cargo:rerun-if-changed=gpu_exports.def");
    }
}
