//! Motor de escaneo en paralelo.
use crate::models::{Category, FileEntry, Progress, ScanItem, StoredItem};
use crate::{disks, registry, safety};
use rayon::prelude::*;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, SystemTime};
use walkdir::{DirEntry, WalkDir};

const DAY: Duration = Duration::from_secs(24 * 3600);
const EXTENSIONS: &[&str] = &["tmp", "log", "bak", "old", "dmp", "chk"];

/// Carpetas en las que el barrido por extensión nunca entra.
const SWEEP_SKIP: &[&str] = &[
    "windows", "system32", "syswow64", "winsxs", "program files", "program files (x86)",
    "programdata", "appdata", "$recycle.bin", "system volume information", "recovery",
    "boot", "efi", "$windows.~bt", "$windows.~ws", "windows.old", "node_modules",
    "steamapps", "xboxgames", "riot games", "windowsapps", "msocache",
];

pub struct Walk {
    pub files: Vec<FileEntry>,
    pub errors: u64,
}

pub struct Ctx<'a> {
    cancel: &'a AtomicBool,
    skipped: AtomicU64,
    next_id: AtomicU32,
}

impl<'a> Ctx<'a> {
    pub fn new(cancel: &'a AtomicBool) -> Self {
        Self { cancel, skipped: AtomicU64::new(0), next_id: AtomicU32::new(1) }
    }

    pub fn skipped(&self) -> u64 {
        self.skipped.load(Ordering::Relaxed)
    }

    fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    /// Recorre `root` sin seguir enlaces ni junctions.
    pub fn walk(&self, root: &Path, keep: impl Fn(&DirEntry) -> bool) -> Walk {
        let mut out = Walk { files: Vec::new(), errors: 0 };
        let entries = WalkDir::new(root).follow_links(false).into_iter().filter_entry(|e| {
            if e.depth() == 0 {
                return true;
            }
            let link = e.metadata().map(|m| safety::is_reparse(&m)).unwrap_or(false);
            !link && keep(e)
        });
        for entry in entries {
            if self.cancelled() {
                break;
            }
            let meta = entry.and_then(|e| e.metadata().map(|m| (e, m)));
            match meta {
                Ok((e, m)) if m.is_file() => out.files.push(FileEntry {
                    size: m.len(),
                    modified: m.modified().ok(),
                    path: e.into_path(),
                }),
                Ok(_) => {}
                Err(_) => out.errors += 1,
            }
        }
        self.skipped.fetch_add(out.errors, Ordering::Relaxed);
        out
    }

    pub fn item(
        &self,
        category: Category,
        label: String,
        root: PathBuf,
        mut files: Vec<FileEntry>,
        default_selected: bool,
        warning: Option<&str>,
    ) -> StoredItem {
        files.retain(|f| !safety::is_protected_file(&f.path));
        let shown = root.to_string_lossy();
        StoredItem {
            public: ScanItem {
                id: self.next_id.fetch_add(1, Ordering::Relaxed),
                category,
                label,
                path: shown.strip_prefix(r"\\?\").unwrap_or(&shown).to_string(),
                size: files.iter().map(|f| f.size).sum(),
                files: files.len() as u64,
                default_selected,
                warning: warning.map(String::from),
            },
            root,
            files,
            remove_root: false,
        }
    }
}

/// Una carpeta conocida que se puede vaciar.
struct Target {
    category: Category,
    label: String,
    path: PathBuf,
    selected: bool,
    min_age: Duration,
    warning: Option<&'static str>,
}

fn env(var: &str) -> Option<PathBuf> {
    std::env::var_os(var).map(PathBuf::from).filter(|p| p.is_absolute())
}

/// Carpeta de Steam según el registro (puede estar en cualquier disco).
fn steam_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use winreg::{enums::HKEY_CURRENT_USER, RegKey};
        let found = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(r"Software\Valve\Steam")
            .and_then(|k| k.get_value::<String, _>("SteamPath"));
        if let Ok(path) = found {
            return Some(PathBuf::from(path.replace('/', "\\")));
        }
    }
    env("ProgramFiles(x86)").map(|p| p.join("Steam"))
}

fn targets() -> Vec<Target> {
    use Category::*;
    let mut t: Vec<Target> = Vec::new();
    let mut add = |category, label: &str, base: &Option<PathBuf>, rel: &str, selected| {
        if let Some(b) = base {
            let path = if rel.is_empty() { b.clone() } else { b.join(rel) };
            t.push(Target {
                category,
                label: label.to_string(),
                path,
                selected,
                min_age: Duration::ZERO,
                warning: None,
            });
        }
    };

    let local = env("LOCALAPPDATA");
    let roaming = env("APPDATA");
    let low = env("USERPROFILE").map(|p| p.join(r"AppData\LocalLow"));
    let profile = env("USERPROFILE");
    let win = env("SystemRoot");
    let data = env("ProgramData");
    let steam = steam_dir();

    // Sistema
    add(System, "Temporales del usuario", &env("TEMP"), "", true);
    add(System, "Temporales de Windows", &win, "Temp", true);
    add(System, "Prefetch", &win, "Prefetch", false);
    add(System, "Minivolcados", &win, "Minidump", true);
    add(System, "CrashDumps", &local, "CrashDumps", true);
    add(System, "Caché de Windows Update", &win, r"SoftwareDistribution\Download", true);

    // GPU y shaders
    add(Gpu, "NVIDIA DXCache", &local, r"NVIDIA\DXCache", true);
    add(Gpu, "NVIDIA GLCache", &local, r"NVIDIA\GLCache", true);
    add(Gpu, "NVIDIA DXCache (LocalLow)", &low, r"NVIDIA\PerDriverVersion\DXCache", true);
    add(Gpu, "NVIDIA NV_Cache", &data, r"NVIDIA Corporation\NV_Cache", true);
    add(Gpu, "Caché de DirectX (D3DSCache)", &local, "D3DSCache", true);
    for name in ["DxCache", "DxcCache", "GLCache", "VkCache"] {
        add(Gpu, &format!("AMD {name}"), &local, &format!(r"AMD\{name}"), true);
    }

    // Discord
    for app in ["discord", "discordptb", "discordcanary"] {
        for sub in ["Cache", "Code Cache", "GPUCache"] {
            add(Apps, &format!("{app}: {sub}"), &roaming, &format!(r"{app}\{sub}"), true);
        }
    }

    // Launchers
    add(Apps, "Steam: caché web", &local, r"Steam\htmlcache", true);
    add(Apps, "Steam: caché HTTP", &steam, r"appcache\httpcache", true);
    add(Apps, "Steam: logs", &steam, "logs", true);
    add(Apps, "Steam: descargas a medias", &steam, r"steamapps\downloading", false);
    add(Apps, "Riot Client: logs", &local, r"Riot Games\Riot Client\Logs", true);
    add(Apps, "Riot Client: caché", &local, r"Riot Games\Riot Client\Cache", true);
    add(Apps, "Spotify: caché web", &local, r"Spotify\Browser\Cache", true);
    add(Apps, "Spotify: datos en caché", &local, r"Spotify\Data", false);

    add(Apps, "Spotifast: caché", &local, r"paolino\spotifast\cache", true);

    // Desarrollo (opcional: se vuelven a descargar)
    add(Dev, "npm", &local, r"npm-cache\_cacache", false);
    add(Dev, "Cargo: paquetes descargados", &profile, r".cargo\registry\cache", false);
    add(Dev, "Cargo: fuentes extraídas", &profile, r".cargo\registry\src", false);
    add(Dev, "pip", &local, r"pip\Cache", false);
    add(Dev, "NuGet: caché HTTP", &local, r"NuGet\v3-cache", false);
    add(Dev, "NuGet: paquetes globales", &profile, r".nuget\packages", false);

    for x in &mut t {
        // No tocar temporales recientes: puede haber instaladores en marcha.
        if x.label.starts_with("Temporales") {
            x.min_age = DAY;
        }
        x.warning = match x.label.as_str() {
            "Prefetch" => Some("Windows lo regenera; el primer arranque de cada app será más lento."),
            "Spotify: datos en caché" => Some("Puede incluir canciones descargadas."),
            "Steam: descargas a medias" => Some("Obliga a repetir descargas pendientes."),
            _ => None,
        };
    }
    browser_targets(&mut t);
    t
}

fn browser_targets(t: &mut Vec<Target>) {
    // Lista cerrada: nada fuera de estas cuatro carpetas.
    const CACHES: &[&str] = &["Cache", "Code Cache", "GPUCache", r"Service Worker\CacheStorage"];
    let (Some(local), roaming) = (env("LOCALAPPDATA"), env("APPDATA")) else { return };

    let mut bases: Vec<(&str, PathBuf)> = vec![
        ("Brave", local.join(r"BraveSoftware\Brave-Browser\User Data")),
        ("Thorium", local.join(r"Thorium\User Data")),
        ("Chrome", local.join(r"Google\Chrome\User Data")),
        ("Edge", local.join(r"Microsoft\Edge\User Data")),
    ];
    for base in [Some(local), roaming].into_iter().flatten() {
        bases.push(("Opera", base.join(r"Opera Software\Opera Stable")));
        bases.push(("Opera GX", base.join(r"Opera Software\Opera GX Stable")));
    }

    for (browser, base) in bases {
        let mut profiles = vec![base.clone()]; // Opera usa la base como perfil
        for e in std::fs::read_dir(&base).into_iter().flatten().flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if n == "Default" || n == "Guest Profile" || n.starts_with("Profile ") {
                profiles.push(e.path());
            }
        }
        for profile in profiles {
            let who = profile.file_name().unwrap_or_default().to_string_lossy().into_owned();
            for sub in CACHES {
                t.push(Target {
                    category: Category::Browser,
                    label: format!("{browser} ({who}): {sub}"),
                    path: profile.join(sub),
                    selected: true,
                    min_age: Duration::ZERO,
                    warning: None,
                });
            }
        }
    }
}

fn older_than(f: &FileEntry, age: Duration) -> bool {
    age.is_zero()
        || f.modified
            .and_then(|m| SystemTime::now().duration_since(m).ok())
            .map(|a| a >= age)
            .unwrap_or(false)
}

fn scan_targets(ctx: &Ctx) -> Vec<StoredItem> {
    targets()
        .into_par_iter()
        .filter_map(|t| {
            let root = safety::validate_root(&t.path)?; // inexistente o no permitida
            let mut files = ctx.walk(&root, |_| true).files;
            files.retain(|f| older_than(f, t.min_age));
            let item = ctx.item(t.category, t.label, root, files, t.selected, t.warning);
            (item.public.files > 0).then_some(item)
        })
        .collect()
}

fn sweep_keep(e: &DirEntry) -> bool {
    if !e.file_type().is_dir() {
        return true;
    }
    let n = e.file_name().to_string_lossy().to_lowercase();
    !SWEEP_SKIP.contains(&n.as_str()) && !n.starts_with('.') && !safety::is_personal(e.path())
}

fn sweep_match(path: &Path) -> Option<String> {
    if path.file_name()?.to_string_lossy().eq_ignore_ascii_case("thumbs.db") {
        return Some("Thumbs.db".into());
    }
    let ext = path.extension()?.to_string_lossy().to_lowercase();
    // En bases de datos LevelDB los .log son datos vivos.
    if ext == "log" && path.parent()?.join("CURRENT").exists() {
        return None;
    }
    EXTENSIONS.contains(&ext.as_str()).then(|| format!(".{ext}"))
}

/// Barrido de todos los discos en busca de temporales huérfanos.
fn scan_drives(ctx: &Ctx, progress: &(impl Fn(Progress) + Sync)) -> Vec<StoredItem> {
    let drives = disks::list();
    let total = drives.len() as u64;
    let done = AtomicU64::new(0);

    drives
        .into_par_iter()
        .flat_map(|d| {
            let Ok(root) = std::fs::canonicalize(&d.mount) else { return Vec::new() };
            let tops: Vec<PathBuf> = std::fs::read_dir(&root)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .collect();
            // Paralelismo por carpeta de primer nivel.
            let found: Vec<(String, FileEntry)> = tops
                .into_par_iter()
                .flat_map_iter(|top| {
                    let name = top.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
                    let skip = SWEEP_SKIP.contains(&name.as_str())
                        || name.starts_with('.')
                        || std::fs::symlink_metadata(&top)
                            .map(|m| safety::is_reparse(&m))
                            .unwrap_or(true);
                    let files = if skip { Vec::new() } else { ctx.walk(&top, sweep_keep).files };
                    files.into_iter().filter_map(|f| {
                        let kind = sweep_match(&f.path)?;
                        (older_than(&f, DAY * 7) && !safety::is_personal(&f.path))
                            .then_some((kind, f))
                    })
                })
                .collect();

            let mut groups = std::collections::BTreeMap::<String, Vec<FileEntry>>::new();
            for (kind, f) in found {
                groups.entry(kind).or_default().push(f);
            }
            progress(Progress {
                stage: format!("Disco {} analizado", d.mount),
                done: done.fetch_add(1, Ordering::Relaxed) + 1,
                total,
            });
            groups
                .into_iter()
                .map(|(kind, files)| {
                    ctx.item(
                        Category::Orphan,
                        format!("Archivos {kind} en {}", d.mount),
                        root.clone(),
                        files,
                        false,
                        Some("Algunos .bak u .old pueden ser copias tuyas. Revisa la lista."),
                    )
                })
                .collect()
        })
        .collect()
}

pub fn run(ctx: &Ctx, progress: impl Fn(Progress) + Sync) -> Vec<StoredItem> {
    let stage = |s: &str, done| progress(Progress { stage: s.into(), done, total: 3 });

    stage("Temporales y cachés", 0);
    let mut items = scan_targets(ctx);
    if !ctx.cancelled() {
        stage("Residuos de apps desinstaladas", 1);
        items.extend(registry::scan_leftovers(ctx));
    }
    if !ctx.cancelled() {
        stage("Barrido de discos", 2);
        items.extend(scan_drives(ctx, &progress));
    }
    items.sort_by(|a, b| b.public.size.cmp(&a.public.size));
    items
}
