//! Borrado (o simulación) de lo que el usuario seleccionó, y Papelera.
use crate::models::{Category, CleanReport, FileEntry, Progress, StoredItem};
use crate::safety;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Borra por handle: aunque alguien cambie una carpeta por un junction entre la
/// comprobación y el borrado, se verifica la ruta real del archivo ya abierto.
#[cfg(windows)]
fn delete_file(path: &Path) -> std::io::Result<()> {
    use std::io::{Error, ErrorKind};
    use std::os::windows::{ffi::OsStringExt, fs::OpenOptionsExt, io::AsRawHandle};
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Storage::FileSystem::*;

    let file = std::fs::OpenOptions::new()
        .access_mode((DELETE | FILE_READ_ATTRIBUTES).0)
        .share_mode((FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE).0)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0)
        .open(path)?;
    let handle = HANDLE(file.as_raw_handle());

    let mut buf = vec![0u16; 32_768];
    let len = unsafe { GetFinalPathNameByHandleW(handle, &mut buf, FILE_NAME_NORMALIZED) } as usize;
    if len == 0 || len >= buf.len() {
        return Err(Error::last_os_error());
    }
    let real = PathBuf::from(std::ffi::OsString::from_wide(&buf[..len]));
    if safety::norm(&real) != safety::norm(path) {
        return Err(Error::new(ErrorKind::PermissionDenied, "la ruta cambió"));
    }

    let info = FILE_DISPOSITION_INFO { DeleteFile: true };
    unsafe {
        SetFileInformationByHandle(
            handle,
            FileDispositionInfo,
            &info as *const _ as *const _,
            std::mem::size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
    }
    .map_err(Error::other)
}

#[cfg(not(windows))]
fn delete_file(path: &Path) -> std::io::Result<()> {
    std::fs::remove_file(path)
}

fn unchanged(f: &FileEntry) -> bool {
    std::fs::symlink_metadata(&f.path)
        .map(|m| m.is_file() && m.len() == f.size && m.modified().ok() == f.modified)
        .unwrap_or(false)
}

/// Elimina carpetas que quedaron vacías, de la más profunda a la menos.
/// `remove_dir` falla si tienen contenido, así que es seguro.
fn prune(dirs: HashSet<PathBuf>, root: &Path, include_root: bool) {
    let mut dirs: Vec<PathBuf> = dirs.into_iter().collect();
    dirs.sort_by_key(|d| std::cmp::Reverse(d.components().count()));
    if include_root {
        dirs.push(root.to_path_buf());
    }
    for d in dirs {
        let inside = safety::is_within(&d, root)
            && (include_root || safety::norm(&d) != safety::norm(root));
        if inside && !safety::has_reparse_ancestor(&d) && !safety::is_personal(&d) {
            let _ = std::fs::remove_dir(&d);
        }
    }
}

pub fn clean_item(item: &StoredItem, dry_run: bool, report: &mut CleanReport) {
    if item.public.category == Category::RecycleBin {
        if !dry_run {
            if let Err(e) = empty_recycle_bin() {
                report.skipped += 1;
                report.errors.push(format!("Papelera: {e}"));
                return;
            }
        }
        report.freed += item.public.size;
        report.deleted += item.public.files;
        return;
    }

    let mut touched = HashSet::new();
    for f in &item.files {
        if !safety::may_delete(&f.path, &item.root) || !unchanged(f) {
            report.skipped += 1;
            continue;
        }
        if !dry_run {
            // En uso o sin permiso: se cuenta y se sigue.
            if delete_file(&f.path).is_err() {
                report.skipped += 1;
                continue;
            }
            let mut dir = f.path.parent();
            while let Some(d) = dir.filter(|d| safety::is_within(d, &item.root)) {
                touched.insert(d.to_path_buf());
                dir = d.parent();
            }
        }
        report.freed += f.size;
        report.deleted += 1;
    }
    // El barrido de discos tiene como raíz la unidad: ahí no se tocan carpetas.
    if !dry_run && item.public.category != Category::Orphan {
        prune(touched, &item.root, item.remove_root);
    }
}

pub fn run(items: &[&StoredItem], dry_run: bool, progress: impl Fn(Progress)) -> CleanReport {
    let mut report = CleanReport { dry_run, ..Default::default() };
    let total = items.len() as u64;
    for (i, item) in items.iter().enumerate() {
        progress(Progress { stage: item.public.label.clone(), done: i as u64, total });
        clean_item(item, dry_run, &mut report);
    }
    progress(Progress { stage: "Terminado".into(), done: total, total });
    report
}

/// (bytes, elementos) en las papeleras de todas las unidades.
#[cfg(windows)]
pub fn recycle_bin_info() -> Option<(u64, u64)> {
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::{SHQueryRecycleBinW, SHQUERYRBINFO};
    let mut info = SHQUERYRBINFO {
        cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32,
        ..Default::default()
    };
    unsafe { SHQueryRecycleBinW(PCWSTR::null(), &mut info) }.ok()?;
    Some((info.i64Size.max(0) as u64, info.i64NumItems.max(0) as u64))
}

#[cfg(windows)]
fn empty_recycle_bin() -> Result<(), String> {
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::*;
    let flags = SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND;
    unsafe { SHEmptyRecycleBinW(None, PCWSTR::null(), flags) }.map_err(|e| e.message())
}

#[cfg(not(windows))]
pub fn recycle_bin_info() -> Option<(u64, u64)> {
    None
}

#[cfg(not(windows))]
fn empty_recycle_bin() -> Result<(), String> {
    Err("solo disponible en Windows".into())
}
