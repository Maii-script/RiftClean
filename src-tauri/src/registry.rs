//! Apps instaladas (registro de Windows) y detección de residuos huérfanos.
use crate::{safety, scanner::Ctx};
use crate::models::{Category, FileEntry, StoredItem};
use rayon::prelude::*;
use serde::Serialize;
use std::collections::HashSet;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

const MIN_SIZE: u64 = 10 * 1024 * 1024;
const MIN_AGE: Duration = Duration::from_secs(60 * 24 * 3600);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledApp {
    pub name: String,
    pub publisher: String,
    pub install_location: String,
}

#[cfg(windows)]
pub fn installed_apps() -> Vec<InstalledApp> {
    use winreg::enums::*;
    use winreg::RegKey;
    const PATH: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";

    let mut out = Vec::new();
    for hive in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
        // Vistas de 64 y 32 bits.
        for view in [KEY_WOW64_64KEY, KEY_WOW64_32KEY] {
            let Ok(key) = RegKey::predef(hive).open_subkey_with_flags(PATH, KEY_READ | view) else {
                continue;
            };
            for sub in key.enum_keys().flatten() {
                let Ok(app) = key.open_subkey_with_flags(&sub, KEY_READ | view) else {
                    continue;
                };
                let get = |v: &str| app.get_value::<String, _>(v).unwrap_or_default();
                let name = get("DisplayName");
                if !name.is_empty() {
                    out.push(InstalledApp {
                        name,
                        publisher: get("Publisher"),
                        install_location: get("InstallLocation"),
                    });
                }
            }
        }
    }
    out.sort_by_key(|a| a.name.to_lowercase());
    out.dedup_by(|a, b| a.name == b.name && a.install_location == b.install_location);
    out
}

#[cfg(not(windows))]
pub fn installed_apps() -> Vec<InstalledApp> {
    Vec::new()
}

/// Carpetas compartidas o del sistema que nunca se consideran residuo.
const IGNORED: &[&str] = &[
    "microsoft", "windows", "packages", "package cache", "programs", "temp", "history",
    "application data", "crashdumps", "connecteddevicesplatform", "comms", "publishers",
    "virtualstore", "d3dscache", "nvidia", "nvidiacorporation", "amd", "ati", "intel",
    "google", "mozilla", "bravesoftware", "thorium", "operasoftware", "npmcache", "npm",
    "pip", "nuget", "riotgames", "steam", "discord", "spotify", "usoprivate", "usoshared",
    "ssh", "regid199106microsoftcom", "softwaredistribution", "templates", "desktop",
    "documents", "startmenu", "oem", "dell", "hp", "lenovo", "asus", "realtek", "dbg",
    "elevateddiagnostics", "isolatedstorage", "identities", "adobe", "paolino",
];

/// Solo letras y números en minúscula.
pub fn key(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Coincidencia deliberadamente amplia: ante la duda, la carpeta NO es huérfana.
pub fn matches(folder: &str, known: &HashSet<String>) -> bool {
    let f = key(folder);
    if f.chars().count() < 3 || IGNORED.contains(&f.as_str()) {
        return true;
    }
    known.iter().any(|k| {
        k == &f || (k.len() >= 4 && f.contains(k.as_str())) || (f.len() >= 4 && k.contains(&f))
    })
}

fn known_names() -> HashSet<String> {
    let mut set = HashSet::new();
    let mut add = |s: &str| {
        let k = key(s);
        if k.len() >= 3 {
            set.insert(k);
        }
    };
    for app in installed_apps() {
        add(&app.name);
        add(&app.publisher);
        // "Visual Studio Code 1.9" también protege la carpeta "Code".
        for word in app.name.split(|c: char| !c.is_alphanumeric()) {
            if word.len() >= 4 {
                add(word);
            }
        }
        for part in PathBuf::from(app.install_location.trim_matches('"')).components() {
            add(&part.as_os_str().to_string_lossy());
        }
    }
    // Apps presentes en disco aunque no tengan clave de desinstalación.
    for var in ["ProgramFiles", "ProgramFiles(x86)"] {
        let Some(dir) = std::env::var_os(var) else { continue };
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            add(&e.file_name().to_string_lossy());
        }
    }
    set
}

pub fn scan_leftovers(ctx: &Ctx) -> Vec<StoredItem> {
    let known = known_names();
    // Sin lista de apps no se puede afirmar que algo sea huérfano.
    if installed_apps().is_empty() {
        return Vec::new();
    }
    let bases: Vec<PathBuf> = ["LOCALAPPDATA", "APPDATA", "ProgramData"]
        .iter()
        .filter_map(|v| std::env::var_os(v).map(PathBuf::from))
        .collect();

    let mut candidates = Vec::new();
    for base in bases {
        for e in std::fs::read_dir(&base).into_iter().flatten().flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) && !matches(&name, &known) {
                candidates.push((name, e.path()));
            }
        }
    }

    let now = SystemTime::now();
    candidates
        .into_par_iter()
        .filter_map(|(name, path)| {
            let root = safety::validate_root(&path)?;
            // Si un subdirectorio pertenece a una app instalada, es carpeta de fabricante.
            let shared = std::fs::read_dir(&root).ok()?.flatten().any(|e| {
                e.file_type().map(|t| t.is_dir()).unwrap_or(false)
                    && known.contains(&key(&e.file_name().to_string_lossy()))
            });
            if shared {
                return None;
            }
            let walk = ctx.walk(&root, |_| true);
            // Lectura incompleta o actividad reciente: no se propone.
            if walk.errors > 0 {
                return None;
            }
            let recent = walk.files.iter().any(|f: &FileEntry| {
                f.modified
                    .and_then(|m| now.duration_since(m).ok())
                    .map(|age| age < MIN_AGE)
                    .unwrap_or(true)
            });
            let size: u64 = walk.files.iter().map(|f| f.size).sum();
            if recent || size <= MIN_SIZE {
                return None;
            }
            let mut item = ctx.item(
                Category::Leftover,
                format!("Posible Residuo Huérfano: {name}"),
                root,
                walk.files,
                false,
                Some("Revisa la carpeta: puede ser una app portátil o guardar partidas y ajustes."),
            );
            item.remove_root = true;
            Some(item)
        })
        .collect()
}
