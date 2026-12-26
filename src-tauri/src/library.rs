use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use urtext_unreal::{
    archives, assets::Frozen, All, Departures, Game, Key, Keys, Mappings, Mounted, OnDisk, PakDepartures, Refused,
};

#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub struct Profile {
    pub folders: Vec<String>,
    pub keyfile: String,
    pub mappings: String,
    pub engine: String,
    pub process: String,
}

#[derive(Debug, Serialize)]
pub struct ArchiveRow {
    pub name: String,
    folder: String,
    bytes: Option<u64>,
    pub status: &'static str,
    error: Option<String>,
}

impl ArchiveRow {
    fn new(folder: &str, name: String) -> Self {
        let bytes = fs::metadata(Path::new(folder).join(&name)).ok().map(|m| m.len());
        Self {
            name,
            folder: folder.into(),
            bytes,
            status: "mounted",
            error: None,
        }
    }

    fn failed(mut self, error: impl ToString) -> Self {
        self.status = "failed";
        self.error = Some(error.to_string());
        self
    }
}

#[derive(Default, Serialize)]
pub struct Report {
    pub mounted: usize,
    pub locked: usize,
    pub archives: Vec<ArchiveRow>,
    pub files: usize,
    pub packages: usize,
}

pub struct Library {
    pub game: Game<OnDisk>,
    pub paths: Vec<String>,
    queries: std::sync::Mutex<Vec<Matches>>,
    pub process: String,
}

pub fn stopped(process: &str) -> Result<()> {
    if process.is_empty() {
        return Ok(());
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let output = std::process::Command::new(Path::new(&std::env::var("SystemRoot")?).join("System32/tasklist.exe"))
            .args(["/NH", "/FO", "CSV", "/FI", &format!("IMAGENAME eq {process}")])
            .creation_flags(0x08000000)
            .output()?;
        ensure!(output.status.success(), "Could not check whether the game is running.");
        if String::from_utf8_lossy(&output.stdout)
            .lines()
            .any(|line| line.split('"').nth(1).is_some_and(|s| s.eq_ignore_ascii_case(process)))
        {
            bail!("Close {process} before reading this game.")
        }
    }
    Ok(())
}

pub fn open(p: Profile) -> Result<(Library, Report)> {
    stopped(&p.process)?;
    ensure!(!p.folders.is_empty(), "Choose a Paks folder.");
    let keys = if p.keyfile.is_empty() {
        Keys::default()
    } else {
        ensure!(
            fs::metadata(&p.keyfile).context("Cannot open the selected key file")?.len() <= 1024 * 1024,
            "Key file exceeds 1 MiB."
        );
        let text = fs::read_to_string(&p.keyfile).context("Cannot read the selected key file")?;
        let mut keys = Vec::new();
        for token in text.trim_start_matches('\u{feff}').split_whitespace() {
            keys.push(
                token
                    .trim_start_matches("0x")
                    .parse::<Key>()
                    .map_err(|_| anyhow::anyhow!("Invalid key file. Use one 64-digit hexadecimal key per line."))?,
            );
        }
        ensure!(!keys.is_empty(), "The key file is empty.");
        keys.into_iter().collect()
    };
    let (pak, dep) = match p.engine.as_str() {
        "kuro" => (
            PakDepartures {
                version: Some(12),
                bits_reordered: true,
                partly_encrypted: true,
                size_first: true,
            },
            Departures {
                unstated: Some(522),
                levels_flagged: true,
                offsets_from_here: true,
                longer_sections: Some("KuroRuntimeLODBias_PackedData2".into()),
                longer_skeletons: true,
                frozen: Some(Frozen {
                    textures: 176,
                    entry: 32,
                }),
                ..Departures::STOCK
            },
        ),
        "ue4" => (
            PakDepartures::STOCK,
            Departures {
                unstated: Some(522),
                ..Departures::STOCK
            },
        ),
        "stock" | "" => (PakDepartures::STOCK, Departures::STOCK),
        _ => bail!("Unknown engine profile."),
    };
    let mut report = Report::default();
    let mut mounted = Mounted::default();
    for dir in &p.folders {
        let mut files = vec![];
        for entry in Path::new(dir).read_dir().with_context(|| format!("Cannot open {dir}"))? {
            let item = entry?;
            let path = item.path();
            let ext = path.extension().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
            if !matches!(&ext[..], "pak" | "utoc" | "ucas") || !item.file_type()?.is_file() {
                continue;
            }
            let name = item.file_name().to_string_lossy().into_owned();
            match OnDisk::open(&path) {
                Ok(f) => files.push((name, f)),
                Err(e) => report.archives.push(ArchiveRow::new(dir, name).failed(e)),
            }
        }
        for file in archives(files) {
            let mut row = ArchiveRow::new(dir, file.name().to_owned());
            match file.open(&keys, pak, &All) {
                Ok(()) => {
                    mounted.mount(file);
                    report.mounted += 1;
                }
                Err(Refused::NoKey(_)) => {
                    report.locked += 1;
                    row.status = "locked";
                }
                Err(e) => row = row.failed(e),
            }
            report.archives.push(row);
        }
    }
    if report.archives.is_empty() {
        bail!("No .pak or .utoc files found. Choose the folder containing the archives directly.")
    }
    let mut game = Game::new(mounted, dep);
    if !p.mappings.is_empty() {
        ensure!(p.mappings.to_ascii_lowercase().ends_with(".usmap"), "Select a .usmap file.");
        ensure!(
            fs::metadata(&p.mappings)?.len() <= 256 << 20,
            "Mappings file exceeds 256 MiB."
        );
        game = game.with_mappings(Mappings::read(&fs::read(&p.mappings).context("Cannot read mappings")?)?);
    }
    let mut paths: Vec<_> = game.files().paths().map(str::to_owned).collect();
    paths.sort_unstable();
    report.files = paths.len();
    report.packages = paths.iter().filter(|s| package(s)).count();
    Ok((
        Library {
            game,
            paths,
            queries: Default::default(),
            process: p.process,
        },
        report,
    ))
}

pub fn package(s: &str) -> bool {
    s.rsplit_once('.')
        .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("uasset") || ext.eq_ignore_ascii_case("umap"))
}

#[derive(Serialize)]
pub struct Page<'a> {
    pub count: usize,
    pub paths: Vec<&'a str>,
}

// Keep only row numbers. A narrower query can reuse an earlier candidate
// set, and moving between pages never needs another scan.
struct Matches {
    packages: bool,
    query: String,
    rows: Vec<usize>,
}
impl Library {
    pub fn search(&self, query: &str, packages: bool, offset: usize) -> Page<'_> {
        let q = query.trim().replace('\\', "/").to_lowercase();
        if q.is_empty() && !packages {
            return Page {
                count: self.paths.len(),
                paths: self.paths.iter().skip(offset).take(80).map(String::as_str).collect(),
            };
        }
        let mut cache = self.queries.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(at) = cache.iter().position(|m| m.packages == packages && m.query == q) {
            let hit = cache.remove(at);
            cache.push(hit);
        } else {
            let terms: Vec<_> = q.split_whitespace().collect();
            let mut lower = String::new();
            let keep = |&i: &usize| {
                let path = &self.paths[i];
                if packages && !package(path) {
                    return false;
                }
                if terms.is_empty() {
                    return true;
                }
                lower.clear();
                if path.is_ascii() {
                    lower.push_str(path);
                    lower.make_ascii_lowercase();
                } else {
                    lower.push_str(&path.to_lowercase())
                }
                terms.iter().all(|s| lower.contains(s))
            };
            let rows = match cache
                .iter()
                .filter(|m| (!m.packages || packages) && q.starts_with(&m.query))
                .min_by_key(|m| m.rows.len())
            {
                Some(previous) => previous.rows.iter().copied().filter(keep).collect(),
                None => (0..self.paths.len()).filter(keep).collect(),
            };
            if cache.len() >= 3 {
                cache.remove(0);
            }
            cache.push(Matches {
                packages,
                query: q,
                rows,
            });
        }
        let rows = &cache[cache.len() - 1].rows;
        Page {
            count: rows.len(),
            paths: rows.iter().skip(offset).take(80).map(|&i| self.paths[i].as_str()).collect(),
        }
    }
}
