//! Pruebas de las reglas de seguridad sobre carpetas de mentira.
use crate::models::{Category, CleanReport};
use crate::{cleaner, registry, safety, scanner};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

fn sandbox(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("riftclean-test-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::canonicalize(dir).unwrap()
}

fn touch(path: &Path) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, b"basura").unwrap();
}

#[test]
fn simula_y_luego_borra_sin_tocar_lo_protegido() {
    let dir = sandbox("clean");
    let root = dir.join("app").join("Cache");
    let junk = root.join("sub").join("a.bin");
    let cookies = root.join("Cookies");
    let outside = dir.join("app").join("fuera.txt");
    [&junk, &cookies, &outside].iter().for_each(|p| touch(p));

    let cancel = AtomicBool::new(false);
    let ctx = scanner::Ctx::new(&cancel);
    let files = ctx.walk(&root, |_| true).files;
    let item = ctx.item(Category::Browser, "x".into(), root.clone(), files, true, None);
    assert_eq!(item.public.files, 1);

    let mut dry = CleanReport::default();
    cleaner::clean_item(&item, true, &mut dry);
    assert_eq!(dry.deleted, 1);
    assert!(junk.exists());

    let mut real = CleanReport::default();
    cleaner::clean_item(&item, false, &mut real);
    assert_eq!((real.deleted, real.skipped), (1, 0));
    assert!(!junk.exists() && cookies.exists() && outside.exists() && root.exists());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn no_borra_un_archivo_modificado_tras_el_analisis() {
    let dir = sandbox("changed");
    let root = dir.join("app").join("Cache");
    let file = root.join("a.bin");
    touch(&file);
    let cancel = AtomicBool::new(false);
    let ctx = scanner::Ctx::new(&cancel);
    let files = ctx.walk(&root, |_| true).files;
    let item = ctx.item(Category::System, "x".into(), root, files, true, None);
    fs::write(&file, b"contenido nuevo mas largo").unwrap();
    let mut report = CleanReport::default();
    cleaner::clean_item(&item, false, &mut report);
    assert_eq!((report.deleted, report.skipped), (0, 1));
    assert!(file.exists());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn rutas_personales_y_raices() {
    for p in [r"C:\Users\ana\Documents\a.tmp", r"\\?\C:\Users\ana\Downloads", r"D:\Users\ana\Desktop\x"] {
        assert!(safety::is_personal(Path::new(p)), "{p}");
    }
    assert!(!safety::is_personal(Path::new(r"C:\Users\ana\AppData\Local\Temp\a")));
    assert!(safety::validate_root(Path::new(r"C:\")).is_none());
    assert!(safety::validate_root(Path::new(r"C:\Windows")).is_none());
}

#[test]
fn coincidencia_de_apps_instaladas() {
    let known: HashSet<String> = ["visualstudiocode", "obsstudio"].map(String::from).into();
    assert!(registry::matches("obs-studio", &known));
    assert!(registry::matches("Code", &known));
    assert!(!registry::matches("AntiguoJuego", &known));
}
