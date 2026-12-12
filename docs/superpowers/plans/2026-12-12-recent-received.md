# 최근 받은 파일 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 방금 받은 파일과 최근 받은 파일을 폴더 화면, 검색, `받은 파일` 화면에서 바로 연다.

**Architecture:** 새 Rust 모듈 `received.rs`가 받은 폴더를 읽어 최신순 목록을 만들고, `lib.rs` 명령이 경로 대신 `path_grant` 임시 번호를 화면에 넘긴다. 열기는 기존 `launch_tool`, `open_folder_with_explorer`를 그대로 쓴다.

**Tech Stack:** Tauri 2, Rust(`windows`, `serde_json`, `tauri-plugin-dialog`), React 19 + TypeScript.

**Spec:** `docs/superpowers/specs/2026-12-12-recent-received-design.md`

## Global Constraints

- 새 패키지 없음, 글꼴 파일 없음. UI 문구는 한국어.
- 화면에는 경로를 넘기지 않는다. 임시 번호, 파일 이름, `place_label`만 넘긴다.
- 파일 목록은 저장하지 않고 밖으로 보내지 않는다. 뒤에서 감시하지 않는다.
- 파일을 옮기거나 지우거나 이름을 바꾸지 않는다.
- 폴더 화면은 최신 3개, 검색은 5개, 전체 화면은 30개. 하위 폴더 2단계까지.
- 기본 폴더: Windows 다운로드 폴더, `문서\카카오톡 받은 파일`, `문서\Messenger Download`(있을 때만).
- 실행 파일 확장자: `exe msi bat cmd ps1 vbs js scr lnk`. 받는 중: `crdownload part tmp`.
- 커밋, 푸시, 릴리스는 사용자가 지시할 때만 한다. 아래 작업에는 커밋 단계를 두지 않는다.

## Review Focus

- 한 폴더를 더했는데 기본 폴더 안쪽일 때: 같은 파일이 두 번 나오지 않는다. (Task 1)
- 확장자가 대문자(`SETUP.EXE`)이거나 이중(`점검.pdf.exe`)일 때: 실행 파일로 본다. (Task 1)
- 폴더를 모두 뺐거나 폴더가 사라졌을 때: 오류가 아니라 빈 목록과 안내가 나온다. (Task 2, 4)
- 목록을 띄운 뒤 파일이 지워졌을 때 누르면: `파일이 없습니다`를 알리고 목록을 새로 읽는다. (Task 4)
- 정션·바로 가기 폴더가 자기 위를 가리킬 때: 따라가지 않는다. (Task 1)

## File Structure

| 파일 | 맡는 일 |
|---|---|
| `src-tauri/src/received.rs` (새) | 폴더 훑기, 거르기, 정렬, 폴더 설정 읽기·쓰기 |
| `src-tauri/src/lib.rs`, `path_grant.rs` | 명령 3개, `GrantOrigin::Recent` |
| `src/services/receivedGroups.ts` (새) | 날짜 묶음(순수 함수) |
| `src/services/receivedService.ts` (새) | 명령 호출과 타입 |
| `src/components/ReceivedPanel.tsx` (새) | 폴더 화면과 검색에 쓰는 목록 |
| `src/pages/ReceivedPage.tsx` (새) | 전체 화면 |
| `tools/check-received.ts` (새) | 날짜 묶음 검사 |

---

### Task 1: 받은 폴더 읽기 (`received.rs`)

**Files:** Create `src-tauri/src/received.rs` / Modify `src-tauri/src/lib.rs`(`mod received;`)

**Produces:**
- `pub struct FoundFile { pub path: PathBuf, pub name: String, pub arrived_ms: u64, pub runnable: bool }`
- `pub fn is_runnable(name: &str) -> bool`
- `pub fn is_partial(name: &str) -> bool`
- `pub fn collect(roots: &[PathBuf], limit: usize, max_visit: usize) -> Vec<FoundFile>`
- `pub const MAX_VISIT: usize = 4000; pub const MAX_DEPTH: u32 = 2;`

- [ ] **Step 1: 실패하는 테스트**

```rust
#[test]
fn runnable_by_last_extension_any_case() {
    for name in ["SETUP.EXE", "점검.pdf.exe", "a.lnk", "b.Ps1"] { assert!(is_runnable(name), "{name}"); }
    for name in ["a.pdf", "exe", "a.exe.txt"] { assert!(!is_runnable(name), "{name}"); }
}
#[test]
fn partial_downloads_are_named() {
    assert!(is_partial("a.crdownload") && is_partial("a.PART") && is_partial("a.tmp"));
    assert!(!is_partial("a.hwpx"));
}
#[test]
fn newest_first_without_partials_deep_or_duplicates() {
    // temp/root에 old.txt를 만든 뒤 100ms 후 sub/new.txt,
    // x.crdownload, a/b/c/deep.txt(3단계)를 만든다.
    let got = collect(&[root.clone(), root.join("sub")], 30, MAX_VISIT);
    assert_eq!(got.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["new.txt", "old.txt"]);
    assert_eq!(collect(&[root], 1, MAX_VISIT).len(), 1);
}
#[test]
fn hidden_files_and_missing_roots_are_skipped() {
    // attrib +h 로 숨긴 h.txt 하나와 없는 폴더
    assert!(collect(&[root, root_missing], 30, MAX_VISIT).is_empty());
}
```

- [ ] **Step 2:** `cargo test received::` (src-tauri) — 함수가 없어 컴파일 실패
- [ ] **Step 3: 구현.** 시각은 `metadata.created()`, 읽지 못하면 `modified()`. `file_type().is_symlink()`인 폴더는 들어가지 않는다. 숨김·시스템 속성(0x2, 0x4)은 뺀다. 중복은 소문자 경로로 거른다. 방문 수가 `max_visit`에 닿으면 멈춘다.
- [ ] **Step 4:** `cargo test received::` 통과

### Task 2: 폴더 설정과 명령

**Files:** Modify `src-tauri/src/received.rs`, `lib.rs`, `path_grant.rs`(`GrantOrigin::Recent` 추가)

**Consumes:** Task 1의 `collect`.

**Produces:**
- `pub struct FolderPrefs { pub added: Vec<String>, pub removed: Vec<String> }` (serde, `Default`)
- `pub fn default_roots(downloads: Option<PathBuf>, documents: Option<PathBuf>) -> Vec<PathBuf>`
- `pub fn effective_roots(defaults: &[PathBuf], prefs: &FolderPrefs) -> Vec<PathBuf>`
- `pub fn add_folder(prefs: &mut FolderPrefs, dir: &Path) -> Result<(), &'static str>` — 드라이브 최상위는 거절, 최대 8개
- `pub fn remove_folder(prefs: &mut FolderPrefs, dir: &Path)`
- 설정 파일: 앱 데이터의 `received-folders.json`(64KB 넘으면 무시)
- 명령 `list_received_files(limit: u32) -> ReceivedList`, `add_received_folder() -> bool`, `remove_received_folder(id: String)`; 모두 `main_window`만 허용
- 응답(camelCase): `ReceivedList { files, folders, batch }`, `files: { name, place, arrivedMs, runnable, launchId, folderId, iconImage? }`, `folders: { id, label }`

- [ ] **Step 1: 실패하는 테스트**

```rust
#[test]
fn removed_defaults_stay_out_until_added_again() {
    let mut prefs = FolderPrefs::default();
    remove_folder(&mut prefs, &dl);
    assert!(effective_roots(&[dl.clone()], &prefs).is_empty());
    add_folder(&mut prefs, &dl).unwrap();
    assert_eq!(effective_roots(&[dl.clone()], &prefs), [dl.clone()]);
}
#[test]
fn drive_root_is_refused() {
    assert!(add_folder(&mut FolderPrefs::default(), Path::new("C:\\")).is_err());
}
#[test]
fn default_roots_keep_only_existing_folders() {
    // documents 아래에 "카카오톡 받은 파일"만 만든다
    assert_eq!(default_roots(Some(dl.clone()), Some(docs)), [dl, kakao]);
}
```

- [ ] **Step 2:** `cargo test received::` 실패 확인
- [ ] **Step 3: 구현.** 다운로드·문서 위치는 `SHGetKnownFolderPath`(`FOLDERID_Downloads`, `FOLDERID_Documents`). `list_received_files`는 `async` + `spawn_blocking`, `limit`는 30 이하로 자른다. 번호는 `book.begin_batch(GrantOrigin::Recent)` 뒤 `remember_launch`로 발급: 파일 `"file"`, 상위 폴더 `"place"`, 설정 폴더 `"place"`. **`runnable`이면 `launchId`는 빈 문자열.** 아이콘은 `shell_icon::search_png_data_url`. 폴더 고르기는 `path_grant.rs`의 `pick_folder` 대화 방식을 따른다. 세 명령을 `generate_handler!`에 등록.
- [ ] **Step 4:** `cargo test --workspace` 통과

### Task 3: 날짜 묶음과 서비스

**Files:** Create `src/services/receivedGroups.ts`, `src/services/receivedService.ts`, `tools/check-received.ts` / Modify `package.json`

**Produces:**
- `export type DayGroup = "오늘" | "어제" | "이번 주" | "이전"`
- `export function dayGroup(arrivedMs: number, nowMs: number): DayGroup` — 주는 월요일 시작, 미래 시각은 `오늘`
- `export function timeLabel(arrivedMs: number, nowMs: number): string` — 1분 안 `방금`, 오늘·어제 `HH:mm`, 그 밖 `M.D`
- `receivedService.ts`: `ReceivedFile`, `ReceivedFolder`, `ReceivedList`(Task 2 응답과 같음), `listReceived(limit: number): Promise<ReceivedList>`, `openReceived(launchId: string)`, `openReceivedPlace(folderId: string)`, `addReceivedFolder(): Promise<boolean>`, `removeReceivedFolder(id: string): Promise<void>`
- `npm run check:received`

- [ ] **Step 1: 실패하는 검사** (`tools/check-received.ts`, `node:assert/strict`; 기준 시각은 2026-12-16 수요일 15:00 로컬)

```ts
assert.equal(dayGroup(at(16, 0, 1), now), "오늘");
assert.equal(dayGroup(at(15, 23, 59), now), "어제");
assert.equal(dayGroup(at(14, 9, 0), now), "이번 주");
assert.equal(dayGroup(at(13, 9, 0), now), "이전"); // 지난 일요일
assert.equal(timeLabel(now - 30_000, now), "방금");
assert.equal(timeLabel(at(15, 17, 48), now), "17:48");
assert.equal(timeLabel(at(2, 9, 0), now), "12.2");
```

- [ ] **Step 2:** `npm run check:received` 실패 확인 (`check:handbook`과 같은 `--experimental-strip-types` 방식)
- [ ] **Step 3: 구현.** `openReceived`는 `launch_tool`, `openReceivedPlace`는 `open_folder_with_explorer`를 부르고 결과의 `ok`, 오류 코드를 그대로 돌려준다(`launcherService`의 처리 방식을 따른다).
- [ ] **Step 4:** `npm run check:received` 통과, `npm run build` 통과

### Task 4: 화면

**Files:** Create `src/components/ReceivedPanel.tsx`, `src/components/ReceivedRow.tsx`, `src/pages/ReceivedPage.tsx` / Modify `src/App.tsx`, `src/pages/ToolGroupPage.tsx`, `src/pages/HomePage.tsx`, `src/services/receivedGroups.ts`, `tools/check-received.ts`

**Consumes:** Task 3 전부.

**Produces:** `View`에 `{ name: "received"; backTo?: View }`, `export function wantsReceived(query: string): boolean`, `ReceivedPanel({ limit, onMore })`

- [ ] **Step 1: 실패하는 검사**

```ts
for (const q of ["받은", "받은 파일", "받은파일", "다운", "다운로드"]) assert.equal(wantsReceived(q), true, q);
for (const q of ["", "받", "파일", "보낸", "급식"]) assert.equal(wantsReceived(q), false, q);
```

- [ ] **Step 2:** `npm run check:received` 실패 확인 후 구현. 띄어쓰기를 없앤 뒤 `받은` 또는 `다운`으로 시작하면 참.
- [ ] **Step 3:** `ReceivedPanel` — 제목 `받은 파일`, `limit`개, `더보기`. 처음 그릴 때와 `panel-shown` 때 다시 읽는다. 비었거나 실패하면 그리지 않는다.
- [ ] **Step 4:** `ToolGroupPage`는 `groupType === "folder"`일 때 목록 위에 `limit={3}`. `HomePage`는 `wantsReceived(검색어)`일 때 검색 결과 위에 `limit={5}`.
- [ ] **Step 5:** `ReceivedPage` — 뒤로, 새로 고침, `이름으로 거르기`, `+ 폴더`, 날짜 묶음, 보는 폴더 이름과 빼기. 실행 파일 줄은 누르면 폴더를 열고 `실행 파일은 폴더에서 확인하세요`. 열기 결과가 `missing`이면 `파일이 없습니다` 후 다시 읽는다. 빈 목록은 `받은 파일이 없습니다`.
- [ ] **Step 6:** `npm run check:received`, `npm run build` 통과.

### Task 5: 기록과 설치 파일

**Files:** `docs/HANDOFF.md`, `docs/IP_DESIGN_LOG.md`, `수정기록.txt`, `src-tauri/tauri.conf.json`, `src/config/app.ts`, `website/src/config.ts`, `website/src/data/releases.ts`

- [ ] **Step 1:** 버전 `0.1.323-YYYYMMDD`(빌드하는 날), 기록 추가. IP 기록에는 참고한 것(이 저장소의 `user_folder`, `path_grant`, Windows 알려진 폴더 공개 API)과 외부 코드 없음을 적는다.
- [ ] **Step 2:** `cargo test --workspace`, `npm run check:received`, `tauri-env.cmd build`, 날짜 이름 복사본.
- [ ] **Step 3: 사용자 확인.** 설치 뒤 파일 하나를 새로 내려받아 홈 맨 위에 `방금`으로 나오고 눌러 열리는지, 카카오톡 받은 파일이 함께 보이는지.
