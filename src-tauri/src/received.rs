//! 받은 파일이 쌓이는 폴더를 읽어 최신순 목록을 만든다. 파일은 바꾸지 않는다.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};

pub const MAX_VISIT: usize = 50_000;
pub const MAX_DEPTH: u32 = 2;

/// 눌러서 바로 여는 형식. 목록에 없으면 실행될 수 있다고 보고 폴더에서 보여 준다.
const OPENABLE: [&str; 38] = [
    "hwp", "hwpx", "hwt", "cell", "show", "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "pps", "ppsx",
    "txt", "csv", "rtf", "odt", "ods", "odp", "md", "png", "jpg", "jpeg", "gif", "bmp", "webp", "tif", "tiff",
    "heic", "mp3", "mp4", "wav", "avi", "mov", "mkv", "zip", "7z",
];
/// 수정한 파일에서 보는 문서 형식.
const DOCUMENTS: [&str; 21] = [
    "hwp", "hwpx", "hwt", "cell", "show", "doc", "docx", "docm", "xls", "xlsx", "xlsm", "ppt", "pptx", "pdf",
    "txt", "csv", "md", "rtf", "odt", "ods", "odp",
];
/// 만들어지는 파일이 많은 폴더. 수정한 파일에서는 들어가지 않는다.
const SKIP_DIRS: [&str; 5] = ["node_modules", "target", "dist", ".git", "AppData"];
const PARTIAL: [&str; 3] = ["crdownload", "part", "tmp"];

pub struct FoundFile {
    pub path: PathBuf,
    pub name: String,
    pub arrived_ms: u64,
    pub folder_only: bool,
}

fn extension_in(name: &str, list: &[&str]) -> bool {
    name.rsplit_once('.')
        .is_some_and(|(_, ext)| list.iter().any(|item| item.eq_ignore_ascii_case(ext)))
}

pub fn folder_only(name: &str) -> bool {
    !extension_in(name, &OPENABLE)
}

pub fn is_partial(name: &str) -> bool {
    extension_in(name, &PARTIAL)
}

#[cfg(windows)]
fn hidden(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    meta.file_attributes() & (0x2 | 0x4) != 0
}

#[cfg(not(windows))]
fn hidden(_meta: &fs::Metadata) -> bool {
    false
}

/// 이 PC에 만들어진 시각. 읽지 못하면 고친 시각을 쓴다.
fn arrived(meta: &fs::Metadata) -> u64 {
    meta.created()
        .or_else(|_| meta.modified())
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |span| span.as_millis() as u64)
}

/// 받은 파일. 이 PC에 온 시각순이다.
pub fn collect(roots: &[PathBuf], limit: usize, max_visit: usize) -> Vec<FoundFile> {
    walk(roots, limit, max_visit, Want::Received)
}

/// 고친 문서. `arrived_ms`에는 고친 시각을 담는다.
pub fn collect_edited(roots: &[PathBuf], limit: usize, max_visit: usize) -> Vec<FoundFile> {
    walk(roots, limit, max_visit, Want::Edited)
}

fn walk(roots: &[PathBuf], limit: usize, max_visit: usize, want: Want) -> Vec<FoundFile> {
    let mut walk = Walk { seen: HashSet::new(), found: Vec::new(), left: max_visit, want };
    // 모든 폴더의 같은 깊이를 먼저 본 뒤 내려간다. 한 폴더의 하위 항목이 다른 폴더를 가리지 않게 한다.
    let mut level: Vec<PathBuf> = roots.to_vec();
    for _ in 0..=MAX_DEPTH {
        let mut below = Vec::new();
        for dir in &level {
            walk.folder(dir, &mut below);
        }
        level = below;
    }
    walk.found.sort_by(|a, b| b.arrived_ms.cmp(&a.arrived_ms));
    walk.found.truncate(limit);
    walk.found
}

/// 파일이 있는 폴더를 앞에 나온 순서대로 겹치지 않게 모은다.
pub fn parent_folders(files: &[FoundFile], limit: usize) -> Vec<(PathBuf, u64)> {
    let mut seen = HashSet::new();
    files
        .iter()
        .filter_map(|file| file.path.parent().map(|dir| (dir.to_path_buf(), file.arrived_ms)))
        .filter(|(dir, _)| seen.insert(key(&dir.to_string_lossy())))
        .take(limit)
        .collect()
}

/// 있는 폴더만, 드라이브 전체와 겹치는 것은 뺀다.
pub fn edited_roots(dirs: &[PathBuf]) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    dirs.iter()
        .filter(|dir| dir.parent().is_some() && dir.is_dir() && seen.insert(key(&dir.to_string_lossy())))
        .cloned()
        .collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Want {
    Received,
    Edited,
}

fn edited_ms(meta: &fs::Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |span| span.as_millis() as u64)
}

struct Walk {
    seen: HashSet<String>,
    found: Vec<FoundFile>,
    left: usize,
    want: Want,
}

impl Walk {
    /// 폴더 하나의 파일을 담고 하위 폴더를 `below`에 넘긴다.
    fn folder(&mut self, dir: &Path, below: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            if self.left == 0 {
                return;
            }
            self.left -= 1;
            let (Ok(kind), Ok(meta)) = (entry.file_type(), entry.metadata()) else {
                continue;
            };
            // 정션과 바로 가기 연결은 따라가지 않는다.
            if kind.is_symlink() || hidden(&meta) {
                continue;
            }
            let path = entry.path();
            let edited = self.want == Want::Edited;
            if kind.is_dir() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if !(edited && SKIP_DIRS.iter().any(|skip| skip.eq_ignore_ascii_case(&name))) {
                    below.push(path);
                }
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if edited && (name.starts_with("~$") || !extension_in(&name, &DOCUMENTS)) {
                continue;
            }
            if is_partial(&name) || !self.seen.insert(path.to_string_lossy().to_lowercase()) {
                continue;
            }
            let when = if edited { edited_ms(&meta) } else { arrived(&meta) };
            self.found.push(FoundFile { arrived_ms: when, folder_only: folder_only(&name), path, name });
        }
    }
}

const ADDED_CAP: usize = 8;
const PREFS_LIMIT: u64 = 64 * 1024;
const MESSENGER_FOLDERS: [&str; 2] = ["카카오톡 받은 파일", "Messenger Download"];

/// 사용자가 더한 폴더와 뺀 폴더. 이 PC의 앱 데이터에만 둔다.
#[derive(Default, Serialize, Deserialize)]
pub struct FolderPrefs {
    #[serde(default)]
    pub added: Vec<String>,
    #[serde(default)]
    pub removed: Vec<String>,
}

fn key(dir: &str) -> String {
    dir.trim_end_matches(['\\', '/']).to_lowercase()
}

pub fn default_roots(downloads: Option<PathBuf>, documents: Option<PathBuf>) -> Vec<PathBuf> {
    let messengers = documents.iter().flat_map(|docs| MESSENGER_FOLDERS.iter().map(|name| docs.join(name)));
    downloads.into_iter().chain(messengers).filter(|dir| dir.is_dir()).collect()
}

pub fn effective_roots(defaults: &[PathBuf], prefs: &FolderPrefs) -> Vec<PathBuf> {
    let mut seen: HashSet<String> = prefs.removed.iter().map(|dir| key(dir)).collect();
    defaults
        .iter()
        .cloned()
        .chain(prefs.added.iter().map(PathBuf::from))
        .filter(|dir| dir.is_dir() && seen.insert(key(&dir.to_string_lossy())))
        .collect()
}

pub fn add_folder(prefs: &mut FolderPrefs, dir: &Path) -> Result<(), &'static str> {
    if !dir.is_absolute() || dir.parent().is_none() || !dir.is_dir() {
        return Err("드라이브 전체는 넣을 수 없습니다. 폴더를 골라 주세요.");
    }
    let text = dir.to_string_lossy().into_owned();
    let want = key(&text);
    prefs.removed.retain(|item| key(item) != want);
    if prefs.added.iter().any(|item| key(item) == want) {
        return Ok(());
    }
    if prefs.added.len() >= ADDED_CAP {
        return Err("폴더는 8개까지 넣을 수 있습니다.");
    }
    prefs.added.push(text);
    Ok(())
}

pub fn remove_folder(prefs: &mut FolderPrefs, dir: &Path) {
    let text = dir.to_string_lossy().into_owned();
    let want = key(&text);
    prefs.added.retain(|item| key(item) != want);
    if !prefs.removed.iter().any(|item| key(item) == want) {
        prefs.removed.push(text);
    }
}

pub fn load_prefs(file: &Path) -> FolderPrefs {
    let small = fs::metadata(file).is_ok_and(|meta| meta.len() <= PREFS_LIMIT);
    small
        .then(|| fs::read_to_string(file).ok())
        .flatten()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save_prefs(file: &Path, prefs: &FolderPrefs) -> Result<(), &'static str> {
    const FAIL: &str = "폴더 설정을 저장하지 못했습니다.";
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent).map_err(|_| FAIL)?;
    }
    let text = serde_json::to_string(prefs).map_err(|_| FAIL)?;
    fs::write(file, text).map_err(|_| FAIL)
}

/// Windows의 알려진 폴더 위치. 옮겨 둔 다운로드·문서 폴더도 따라간다.
#[cfg(windows)]
fn known_dir(id: &windows_core::GUID) -> Option<PathBuf> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{SHGetKnownFolderPath, KNOWN_FOLDER_FLAG};
    unsafe {
        let raw = SHGetKnownFolderPath(id, KNOWN_FOLDER_FLAG(0), None).ok()?;
        let text = raw.to_string().ok();
        CoTaskMemFree(Some(raw.0 as *const core::ffi::c_void));
        text.map(PathBuf::from)
    }
}

pub fn system_roots() -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Shell::{FOLDERID_Documents, FOLDERID_Downloads};
        default_roots(known_dir(&FOLDERID_Downloads), known_dir(&FOLDERID_Documents))
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

/// 바탕화면과 문서의 실제 위치.
pub fn desk_and_documents() -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_Documents};
        [known_dir(&FOLDERID_Desktop), known_dir(&FOLDERID_Documents)].into_iter().flatten().collect()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::thread::sleep;
    use std::time::Duration;

    struct Temp(PathBuf);
    impl Temp {
        fn new(tag: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("received-{tag}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Temp(dir)
        }
        fn file(&self, rel: &str) -> PathBuf {
            let path = self.0.join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, b"x").unwrap();
            path
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn names(found: &[FoundFile]) -> Vec<&str> {
        found.iter().map(|item| item.name.as_str()).collect()
    }

    /// 문서·그림·영상·압축만 눌러서 연다. 나머지는 폴더에서 보여 준다.
    #[test]
    fn only_known_document_types_open_on_click() {
        for name in ["공문.HWP", "a.hwpx", "b.pdf", "c.xlsx", "d.PNG", "e.zip", "f.mp4"] {
            assert!(!folder_only(name), "{name}");
        }
        let risky = [
            "SETUP.EXE", "점검.pdf.exe", "a.lnk", "b.Ps1", "공문.hta", "점검.pdf.pif", "a.com", "a.wsf", "a.vbe",
            "a.jse", "a.cpl", "a.msc", "a.msp", "a.application", "a.scf", "a.url", "a.website", "a.reg", "a.iso",
            "a.img", "a.vhdx", "a.html", "a.svg", "a.xlsm", "a.docm", "이름없음", "exe", "a.",
        ];
        for name in risky {
            assert!(folder_only(name), "{name}");
        }
    }

    #[test]
    fn partial_downloads_are_named() {
        assert!(is_partial("a.crdownload") && is_partial("a.PART") && is_partial("a.tmp"));
        assert!(!is_partial("a.hwpx"));
    }

    #[test]
    fn newest_first_without_partials_deep_or_duplicates() {
        let temp = Temp::new("order");
        temp.file("old.txt");
        sleep(Duration::from_millis(120));
        temp.file("sub/new.txt");
        temp.file("x.crdownload");
        temp.file("a/b/c/deep.txt");
        let got = collect(&[temp.0.clone(), temp.0.join("sub")], 30, MAX_VISIT);
        assert_eq!(names(&got), ["new.txt", "old.txt"]);
        assert_eq!(collect(&[temp.0.clone()], 1, MAX_VISIT).len(), 1);
    }

    #[test]
    fn hidden_files_and_missing_roots_are_skipped() {
        let temp = Temp::new("hidden");
        let hidden = temp.file("h.txt");
        let done = std::process::Command::new("attrib").arg("+h").arg(&hidden).status().unwrap();
        assert!(done.success());
        assert!(collect(&[temp.0.clone(), temp.0.join("none")], 30, MAX_VISIT).is_empty());
    }

    /// 자기 위를 가리키는 정션은 따라가지 않는다.
    #[test]
    fn junction_loops_are_not_followed() {
        let temp = Temp::new("loop");
        temp.file("one.txt");
        let link = temp.0.join("back");
        let done = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(&temp.0)
            .output()
            .unwrap();
        assert!(done.status.success());
        let got = collect(&[temp.0.clone()], 30, MAX_VISIT);
        let _ = fs::remove_dir(&link);
        assert_eq!(names(&got), ["one.txt"]);
    }

    #[test]
    fn removed_defaults_stay_out_until_added_again() {
        let temp = Temp::new("prefs");
        let dl = temp.0.clone();
        let mut prefs = FolderPrefs::default();
        remove_folder(&mut prefs, &dl);
        assert!(effective_roots(&[dl.clone()], &prefs).is_empty());
        add_folder(&mut prefs, &dl).unwrap();
        assert_eq!(effective_roots(&[dl.clone()], &prefs), [dl.clone()]);
    }

    #[test]
    fn drive_root_and_ninth_folder_are_refused() {
        assert!(add_folder(&mut FolderPrefs::default(), Path::new("C:\\")).is_err());
        let temp = Temp::new("cap");
        let mut prefs = FolderPrefs::default();
        for n in 0..9 {
            let dir = temp.0.join(n.to_string());
            fs::create_dir_all(&dir).unwrap();
            assert_eq!(add_folder(&mut prefs, &dir).is_ok(), n < 8);
        }
    }

    #[test]
    fn default_roots_keep_only_existing_folders() {
        let temp = Temp::new("roots");
        let dl = temp.0.join("dl");
        let docs = temp.0.join("docs");
        let kakao = docs.join("카카오톡 받은 파일");
        fs::create_dir_all(&dl).unwrap();
        fs::create_dir_all(&kakao).unwrap();
        assert_eq!(default_roots(Some(dl.clone()), Some(docs)), [dl, kakao]);
    }

    #[test]
    fn prefs_survive_a_round_trip_and_bad_files_are_ignored() {
        let temp = Temp::new("store");
        let file = temp.0.join("received-folders.json");
        let mut prefs = FolderPrefs::default();
        add_folder(&mut prefs, &temp.0).unwrap();
        save_prefs(&file, &prefs).unwrap();
        assert_eq!(load_prefs(&file).added, prefs.added);
        fs::write(&file, b"not json").unwrap();
        assert!(load_prefs(&file).added.is_empty());
    }

    /// 한 폴더의 하위 항목이 많아도 다른 폴더의 맨 위 파일은 먼저 본다.
    #[test]
    fn every_root_is_read_before_any_subfolder() {
        let temp = Temp::new("fair");
        for n in 0..5 {
            temp.file(&format!("a/sub/{n}.txt"));
        }
        temp.file("b/new.txt");
        let got = collect(&[temp.0.join("a"), temp.0.join("b")], 30, 3);
        assert!(names(&got).contains(&"new.txt"), "{:?}", names(&got));
    }

    #[test]
    fn edited_keeps_documents_newest_change_first() {
        let temp = Temp::new("edited");
        let first = temp.file("보고.hwp");
        temp.file("sub/예산.xlsx");
        temp.file("그림.png");
        temp.file("run.exe");
        temp.file("~$보고.docx");
        temp.file("node_modules/a.md");
        temp.file("target/b.txt");
        temp.file("Dist/c.txt");
        sleep(Duration::from_millis(120));
        fs::write(&first, b"changed").unwrap();
        let got = collect_edited(&[temp.0.clone()], 30, MAX_VISIT);
        assert_eq!(names(&got), ["보고.hwp", "예산.xlsx"]);
        assert!(got[0].arrived_ms > got[1].arrived_ms);
    }

    #[test]
    fn work_folders_are_parents_once_in_recent_order() {
        let temp = Temp::new("places");
        temp.file("old/a.txt");
        sleep(Duration::from_millis(120));
        temp.file("new/b.txt");
        temp.file("new/c.txt");
        let files = collect_edited(&[temp.0.clone()], 30, MAX_VISIT);
        let got = parent_folders(&files, 3);
        assert_eq!(got.iter().map(|item| item.0.clone()).collect::<Vec<_>>(), [temp.0.join("new"), temp.0.join("old")]);
        assert_eq!(parent_folders(&files, 1).len(), 1);
    }

    #[test]
    fn edited_roots_skip_drive_roots_and_repeats() {
        let temp = Temp::new("eroots");
        let got = edited_roots(&[temp.0.clone(), PathBuf::from("C:\\"), temp.0.clone(), temp.0.join("none")]);
        assert_eq!(got, [temp.0.clone()]);
    }
}
