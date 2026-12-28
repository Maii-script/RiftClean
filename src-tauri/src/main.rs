// Sin consola en la versión final.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cleaner;
mod disks;
mod models;
mod registry;
mod safety;
mod scanner;
#[cfg(test)]
mod tests;

use models::*;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tauri::{AppHandle, Emitter, State};

#[derive(Default)]
struct Shared {
    busy: AtomicBool,
    cancel: AtomicBool,
    last_id: AtomicU64,
    /// Resultado del último análisis: lo único que se puede borrar.
    last_scan: Mutex<Option<(u64, Vec<StoredItem>)>>,
}

type AppState<'a> = State<'a, Arc<Shared>>;

/// Impide dos operaciones simultáneas; se libera solo al salir del ámbito.
struct Busy(Arc<Shared>);

impl Busy {
    fn acquire(shared: &Arc<Shared>) -> Result<Self, String> {
        if shared.busy.swap(true, Ordering::SeqCst) {
            return Err("Ya hay una operación en curso".into());
        }
        Ok(Busy(shared.clone()))
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        self.0.busy.store(false, Ordering::SeqCst);
    }
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_disks() -> Result<Vec<disks::DiskInfo>, String> {
    blocking(disks::list).await
}

#[tauri::command]
async fn list_installed_apps() -> Result<Vec<registry::InstalledApp>, String> {
    blocking(registry::installed_apps).await
}

#[tauri::command]
async fn scan(app: AppHandle, state: AppState<'_>) -> Result<ScanReport, String> {
    let shared = state.inner().clone();
    let guard = Busy::acquire(&shared)?;
    shared.cancel.store(false, Ordering::SeqCst);

    blocking(move || {
        let _guard = guard;
        let start = Instant::now();
        let ctx = scanner::Ctx::new(&shared.cancel);
        let mut items = scanner::run(&ctx, |p| {
            let _ = app.emit("scan-progress", p);
        });

        if let Some((size, count)) = cleaner::recycle_bin_info().filter(|(_, n)| *n > 0) {
            let mut bin = ctx.item(
                Category::RecycleBin,
                "Papelera de reciclaje".into(),
                Default::default(),
                Vec::new(),
                false,
                Some("El vaciado es definitivo."),
            );
            bin.public.size = size;
            bin.public.files = count;
            items.push(bin);
        }

        let id = shared.last_id.fetch_add(1, Ordering::SeqCst) + 1;
        let report = ScanReport {
            scan_id: id,
            total_size: items.iter().map(|i| i.public.size).sum(),
            total_files: items.iter().map(|i| i.public.files).sum(),
            items: items.iter().map(|i| i.public.clone()).collect(),
            skipped: ctx.skipped(),
            elapsed_ms: start.elapsed().as_millis() as u64,
            cancelled: shared.cancel.load(Ordering::SeqCst),
        };
        *shared.last_scan.lock().unwrap_or_else(|e| e.into_inner()) = Some((id, items));
        report
    })
    .await
}

#[tauri::command]
fn cancel_scan(state: AppState<'_>) {
    state.cancel.store(true, Ordering::SeqCst);
}

/// Primeras rutas de un elemento, para revisarlo antes de borrar.
#[tauri::command]
fn preview_item(state: AppState<'_>, scan_id: u64, item_id: u32) -> Vec<String> {
    // try_lock: nunca bloquear la interfaz mientras se limpia.
    let Ok(scan) = state.last_scan.try_lock() else { return Vec::new() };
    scan.iter()
        .filter(|(id, _)| *id == scan_id)
        .flat_map(|(_, items)| items.iter().filter(|i| i.public.id == item_id))
        .flat_map(|i| i.files.iter().take(500))
        .map(|f| f.path.to_string_lossy().trim_start_matches(r"\\?\").to_string())
        .collect()
}

#[tauri::command]
async fn clean(
    app: AppHandle,
    state: AppState<'_>,
    request: CleanRequest,
) -> Result<CleanReport, String> {
    if !request.dry_run && !request.confirmed {
        return Err("La limpieza real requiere confirmación".into());
    }
    let shared = state.inner().clone();
    let guard = Busy::acquire(&shared)?;

    blocking(move || {
        let _guard = guard;
        let mut scan = shared.last_scan.lock().unwrap_or_else(|e| e.into_inner());
        let items: Vec<&StoredItem> = match scan.as_ref() {
            Some((id, items)) if *id == request.scan_id => items
                .iter()
                .filter(|i| request.item_ids.contains(&i.public.id))
                .collect(),
            _ => return Err("El análisis caducó: vuelve a analizar".to_string()),
        };
        let report = cleaner::run(&items, request.dry_run, |p| {
            let _ = app.emit("clean-progress", p);
        });
        // Tras borrar de verdad, hay que volver a analizar.
        if !request.dry_run {
            *scan = None;
        }
        Ok(report)
    })
    .await?
}

fn main() {
    tauri::Builder::default()
        .manage(Arc::new(Shared::default()))
        .invoke_handler(tauri::generate_handler![
            list_disks,
            list_installed_apps,
            scan,
            cancel_scan,
            preview_item,
            clean
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar RiftClean");
}
