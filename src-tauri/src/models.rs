//! Tipos compartidos entre los módulos y con el frontend (IPC vía serde).
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    System,
    Gpu,
    Browser,
    Apps,
    Dev,
    Orphan,
    Leftover,
    RecycleBin,
}

/// Lo que ve el frontend: una fila con checkbox.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanItem {
    pub id: u32,
    pub category: Category,
    pub label: String,
    pub path: String,
    pub size: u64,
    pub files: u64,
    pub default_selected: bool,
    pub warning: Option<String>,
}

#[derive(Debug, Clone)]
pub struct FileEntry {
    /// Ruta canónica (formato `\\?\C:\...`) capturada durante el análisis.
    pub path: PathBuf,
    pub size: u64,
    pub modified: Option<SystemTime>,
}

/// Versión interna: las rutas nunca salen del backend como orden de borrado.
#[derive(Debug, Clone)]
pub struct StoredItem {
    pub public: ScanItem,
    pub root: PathBuf,
    pub files: Vec<FileEntry>,
    /// Solo para residuos huérfanos: eliminar también la carpeta si queda vacía.
    pub remove_root: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanReport {
    pub scan_id: u64,
    pub items: Vec<ScanItem>,
    pub total_size: u64,
    pub total_files: u64,
    /// Entradas que no se pudieron leer (acceso denegado, etc.).
    pub skipped: u64,
    pub elapsed_ms: u64,
    pub cancelled: bool,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanRequest {
    pub scan_id: u64,
    pub item_ids: Vec<u32>,
    /// Si el frontend no lo envía, se simula.
    #[serde(default = "yes")]
    pub dry_run: bool,
    /// Obligatorio en `true` para borrar de verdad.
    #[serde(default)]
    pub confirmed: bool,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanReport {
    pub dry_run: bool,
    pub freed: u64,
    pub deleted: u64,
    pub skipped: u64,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Progress {
    pub stage: String,
    pub done: u64,
    pub total: u64,
}
