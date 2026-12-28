//! Reglas de seguridad. Todo borrado pasa obligatoriamente por aquí.
use std::fs;
use std::path::{Component, Path, PathBuf};

/// Nombres que jamás se borran, estén donde estén (datos de navegador).
const PROTECTED_FILES: &[&str] = &[
    "login data", "login data for account", "cookies", "bookmarks", "history",
    "web data", "local state", "preferences", "key4.db", "logins.json", "ntuser.dat",
];

/// Carpetas personales dentro de C:\Users\<usuario>\
const PERSONAL: &[&str] = &[
    "documents", "pictures", "desktop", "downloads", "music", "videos",
    "favorites", "saved games", "contacts", ".ssh", ".gnupg",
];

/// Minúsculas, separador `\` y sin el prefijo `\\?\`, para comparar.
pub fn norm(p: &Path) -> String {
    let s = p.to_string_lossy().replace('/', "\\").to_lowercase();
    let s = s.strip_prefix(r"\\?\").unwrap_or(&s);
    s.trim_end_matches('\\').to_string()
}

pub fn is_within(path: &Path, base: &Path) -> bool {
    let (p, b) = (norm(path), norm(base));
    !b.is_empty() && (p == b || p.starts_with(&format!("{b}\\")))
}

/// Enlaces simbólicos, junctions y otros puntos de reanálisis.
pub fn is_reparse(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        meta.file_attributes() & 0x400 != 0 || meta.file_type().is_symlink()
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}

/// `true` si la ruta o alguno de sus ancestros es un enlace.
pub fn has_reparse_ancestor(path: &Path) -> bool {
    path.ancestors()
        .filter(|a| a.parent().is_some())
        .any(|a| fs::symlink_metadata(a).map(|m| is_reparse(&m)).unwrap_or(true))
}

fn known_personal_dirs() -> Vec<PathBuf> {
    // Usa las Known Folders reales, aunque estén redirigidas a otro disco u OneDrive.
    let mut v: Vec<PathBuf> = [
        dirs::document_dir(),
        dirs::picture_dir(),
        dirs::desktop_dir(),
        dirs::download_dir(),
        dirs::audio_dir(),
        dirs::video_dir(),
    ]
    .into_iter()
    .flatten()
    .collect();
    for var in ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"] {
        if let Some(p) = std::env::var_os(var) {
            v.push(PathBuf::from(p));
        }
    }
    v
}

pub fn is_personal(path: &Path) -> bool {
    let n = norm(path);
    let parts: Vec<&str> = n.split('\\').collect();
    // x:\users\<nombre>\<carpeta>\...
    if parts.len() >= 4 && parts[1] == "users" {
        let folder = parts[3];
        if PERSONAL.contains(&folder) || folder.starts_with("onedrive") {
            return true;
        }
    }
    known_personal_dirs().iter().any(|d| is_within(path, d))
}

pub fn is_protected_file(path: &Path) -> bool {
    path.file_name()
        .map(|f| {
            let f = f.to_string_lossy().to_lowercase();
            let base = f.strip_suffix("-journal").unwrap_or(&f);
            PROTECTED_FILES.contains(&base)
        })
        .unwrap_or(true)
}

/// Una raíz de limpieza válida: absoluta, profunda, no personal y sin enlaces.
/// Devuelve su forma canónica.
pub fn validate_root(root: &Path) -> Option<PathBuf> {
    if !root.is_absolute() || has_reparse_ancestor(root) {
        return None;
    }
    let canon = fs::canonicalize(root).ok()?;
    let depth = canon
        .components()
        .filter(|c| matches!(c, Component::Normal(_)))
        .count();
    // Nunca la raíz de un disco, ni C:\Windows, C:\Users, etc.
    if depth < 2 || is_personal(&canon) || !canon.is_dir() {
        return None;
    }
    Some(canon)
}

/// Última comprobación antes de borrar un archivo concreto.
pub fn may_delete(file: &Path, root: &Path) -> bool {
    is_within(file, root)
        && norm(file) != norm(root)
        && !file.components().any(|c| matches!(c, Component::ParentDir))
        && !is_protected_file(file)
        && !is_personal(file)
        && !has_reparse_ancestor(file)
}
