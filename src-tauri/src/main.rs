#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod library;
mod preview;
use library::{Library, Profile, Report};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use tauri::{ipc::Response, Manager, State};

type Active = Mutex<Option<Arc<Library>>>;
type Reply<T> = Result<T, String>;

fn failure(e: impl std::fmt::Display) -> String {
    format!("{e:#}")
}
fn current(state: &Active) -> Reply<Arc<Library>> {
    state
        .lock()
        .map_err(failure)?
        .clone()
        .ok_or_else(|| "Open a game first.".into())
}
async fn task<T: Send + 'static>(f: impl FnOnce() -> anyhow::Result<T> + Send + 'static) -> Reply<T> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(failure)?
        .map_err(failure)
}

#[tauri::command]
async fn mount(state: State<'_, Active>, profile: Profile) -> Reply<Report> {
    *state.lock().map_err(failure)? = None;
    let (library, report) = task(move || library::open(profile)).await?;
    *state.lock().map_err(failure)? = Some(Arc::new(library));
    Ok(report)
}

#[tauri::command]
fn close_game(state: State<Active>) -> Reply<()> {
    *state.lock().map_err(failure)? = None;
    Ok(())
}

#[tauri::command]
async fn search(state: State<'_, Active>, query: String, packages: bool, offset: usize) -> Reply<Value> {
    let game = current(&state)?;
    task(move || Ok(serde_json::to_value(game.search(&query, packages, offset))?)).await
}

#[tauri::command]
async fn preview(state: State<'_, Active>, path: String) -> Reply<Response> {
    let game = current(&state)?;
    task(move || game.preview(&path).map(Response::new)).await
}

fn sample(dir: &std::path::Path) -> anyhow::Result<Profile> {
    std::fs::create_dir_all(dir)?;
    for (name, bytes) in [
        ("Art.pak", include_bytes!(concat!(env!("OUT_DIR"), "/Art.pak")).as_slice()),
        (
            "Study.utoc",
            include_bytes!(concat!(env!("OUT_DIR"), "/Study.utoc")).as_slice(),
        ),
        (
            "Study.ucas",
            include_bytes!(concat!(env!("OUT_DIR"), "/Study.ucas")).as_slice(),
        ),
        (
            "Study.usmap",
            include_bytes!(concat!(env!("OUT_DIR"), "/Study.usmap")).as_slice(),
        ),
    ] {
        let file = dir.join(name);
        if !file.exists() {
            std::fs::write(file, bytes)?
        }
    }
    Ok(Profile {
        engine: "ue4".into(),
        folders: vec![dir.to_string_lossy().into()],
        mappings: dir.join("Study.usmap").to_string_lossy().into(),
        ..Default::default()
    })
}

#[tauri::command]
fn profiles(app: tauri::AppHandle) -> Reply<Vec<Value>> {
    let sample = sample(&app.path().app_local_data_dir().map_err(failure)?.join("Sample-v3")).map_err(failure)?;
    let mut list = vec![
        json!({"id":"sample","name":"Sample library","engine":"ue4","folders":sample.folders,"mappings":sample.mappings,"process":"","keyfile":""}),
    ];
    for (id, name, relative, engine, process) in [
        (
            "wuwa",
            "Wuthering Waves",
            r"Wuthering Waves\Wuthering Waves Game\Client\Content\Paks",
            "kuro",
            "Client-Win64-Shipping.exe",
        ),
        (
            "nte",
            "Neverness to Everness",
            r"Neverness To Everness\Client\WindowsNoEditor\HT\Content\Paks",
            "stock",
            "HTGame.exe",
        ),
        (
            "silver",
            "Silver Palace",
            r"SilverPalaceLauncherGlobal\Silver Palace\SilverPalace\Content\Paks",
            "stock",
            "SilverPalaceClient-Win64-Shipping.exe",
        ),
    ] {
        for drive in ["C", "D", "E", "V"] {
            let folder = format!(r"{drive}:\Games\{relative}");
            if std::path::Path::new(&folder).is_dir() {
                list.push(json!({"id":id,"name":name,"engine":engine,"folders":[folder],"process":process,"mappings":"","keyfile":""}));
                break;
            }
        }
    }
    Ok(list)
}

#[tauri::command]
async fn thumbnails(state: State<'_, Active>, paths: Vec<String>) -> Reply<Response> {
    let game = current(&state)?;
    task(move || {
        anyhow::ensure!(paths.len() <= 10, "Batch too large");
        library::stopped(&game.process)?;
        let mut bytes = Vec::new();
        for path in paths {
            let thumb = game.thumbnail(&path).unwrap_or_default();
            bytes.extend_from_slice(&(thumb.len() as u32).to_le_bytes());
            bytes.extend(thumb)
        }
        Ok(Response::new(bytes))
    })
    .await
}

fn main() {
    tauri::Builder::default()
        .manage(Active::default())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            mount, close_game, search, preview, profiles, thumbnails
        ])
        .run(tauri::generate_context!())
        .expect("Folio could not start");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sample_archive_to_preview() {
        let (game, report) = library::open(sample(std::path::Path::new(env!("OUT_DIR"))).unwrap()).unwrap();
        assert_eq!(report.mounted, 2, "{:?}", report.archives);
        assert_eq!(report.archives.len(), 2);
        assert!(report.archives.iter().all(|a| a.status == "mounted" && !a.name.is_empty()));
        assert_eq!(game.search("ART jade", true, 0).count, 1);
        for (name, kind) in [
            ("Jade", "Texture"),
            ("SM_Elixir.uasset", "Static mesh"),
            ("T_Amber.uexp", "File"),
        ] {
            let found = game.search(name, false, 0);
            let path = found.paths[0];
            let data = game.preview(path).unwrap();
            let start = 4 + u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
            let info: Value = serde_json::from_slice(&data[4..start]).unwrap();
            assert_eq!(info["kind"], kind);
            assert!(data.len() > start);
            if kind == "Texture" {
                assert_eq!(data.len() - start, 64 * 64 * 4)
            }
        }
        let page = game.search("", true, 0);
        assert_eq!(page.count, 16);
        assert_eq!(game.search("ART", false, 0).count, 31);
        assert_eq!(game.search("ART jade", false, 0).count, 2);
        assert_eq!(game.search("ART jade", true, 0).count, 1);
        assert_eq!(game.search(r"Content\Art\SM", true, 0).count, 1);
        assert_eq!(game.search("ART", false, 30).paths.len(), 1);
        assert_eq!(game.search("", false, 0).count, 31);
        assert_eq!(game.search("aRt", true, 15).paths.len(), 1);
        for path in page.paths {
            let thumb = game.thumbnail(path).unwrap();
            let start = 4 + u32::from_le_bytes(thumb[..4].try_into().unwrap()) as usize;
            if path.contains("T_") {
                assert_eq!(thumb.len() - start, 64 * 64 * 4)
            }
        }
        assert!(game.preview("../unknown").is_err());
    }
    #[test]
    fn invalid_key_files_do_not_echo_their_contents() {
        let dir = std::path::Path::new(env!("OUT_DIR"));
        let mut profile = sample(dir).unwrap();
        let bad = dir.join("invalid.txt");
        std::fs::write(&bad, "invalid test input").unwrap();
        profile.keyfile = bad.to_string_lossy().into();
        let error = library::open(profile).err().unwrap().to_string();
        assert!(error.starts_with("Invalid key file"));
        assert!(!error.contains("invalid test input"));
    }
    #[test]
    #[ignore = "Requires a closed local game and FOLIO_PAKS"]
    fn installed() {
        let p = Profile {
            engine: std::env::var("FOLIO_ENGINE").unwrap_or_default(),
            folders: vec![std::env::var("FOLIO_PAKS").unwrap()],
            process: std::env::var("FOLIO_PROCESS").unwrap(),
            ..Default::default()
        };
        let (game, report) = library::open(p).unwrap();
        assert_eq!(report.archives.iter().filter(|a| a.status == "locked").count(), report.locked);
        assert_eq!(
            report.archives.iter().filter(|a| a.status == "mounted").count(),
            report.mounted
        );
        println!(
            "{} mounted, {} locked, {} files, {} packages",
            report.mounted, report.locked, report.files, report.packages
        );
        for (query, offset) in [("actor", 0), ("actor 10200", 0), ("actor 10200", 80), ("actor", 80)] {
            let start = std::time::Instant::now();
            let page = game.search(query, false, offset);
            println!("{} hits at {} in {:?}", page.count, offset, start.elapsed());
        }
        if let Some(path) = game.paths.first() {
            println!("Preview bytes: {}", game.preview(path).unwrap().len());
        }
    }
}
