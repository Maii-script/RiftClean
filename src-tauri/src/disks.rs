//! Detección de unidades montadas y su espacio.
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskInfo {
    pub mount: String,
    pub label: String,
    pub file_system: String,
    pub removable: bool,
    pub total: u64,
    pub free: u64,
    pub used: u64,
}

#[cfg(windows)]
pub fn list() -> Vec<DiskInfo> {
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{
        GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
    };
    use windows::Win32::System::WindowsProgramming::{DRIVE_FIXED, DRIVE_REMOVABLE};

    let mask = unsafe { GetLogicalDrives() };
    let mut out = Vec::new();
    for i in 0..26u8 {
        if mask & (1 << i) == 0 {
            continue;
        }
        let mount = format!("{}:\\", (b'A' + i) as char);
        let wide: Vec<u16> = mount.encode_utf16().chain([0]).collect();
        let root = PCWSTR(wide.as_ptr());
        let kind = unsafe { GetDriveTypeW(root) };
        // Se ignoran unidades de red y ópticas.
        if kind != DRIVE_FIXED && kind != DRIVE_REMOVABLE {
            continue;
        }
        let (mut total, mut free) = (0u64, 0u64);
        if unsafe { GetDiskFreeSpaceExW(root, None, Some(&mut total), Some(&mut free)) }.is_err() {
            continue; // lector vacío o volumen bloqueado
        }
        let mut name = [0u16; 261];
        let mut fs = [0u16; 261];
        let _ = unsafe {
            GetVolumeInformationW(root, Some(&mut name), None, None, None, Some(&mut fs))
        };
        let text = |b: &[u16]| {
            let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
            String::from_utf16_lossy(&b[..end])
        };
        out.push(DiskInfo {
            mount,
            label: text(&name),
            file_system: text(&fs),
            removable: kind == DRIVE_REMOVABLE,
            total,
            free,
            used: total.saturating_sub(free),
        });
    }
    out
}

#[cfg(not(windows))]
pub fn list() -> Vec<DiskInfo> {
    Vec::new()
}
