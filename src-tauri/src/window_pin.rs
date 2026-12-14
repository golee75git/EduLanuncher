//! 열려 있는 다른 창을 항상 위로 두고 되돌린다.
//! 창 핸들과 실행 파일 경로는 이 모듈 밖(화면)으로 넘기지 않고, 창 제목은 저장하지 않는다.

use std::sync::atomic::{AtomicIsize, AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

const CLOSED: &str = "창이 닫혔습니다.";
const HUNG: &str = "응답이 없는 창은 바꾸지 않습니다.";
const NOT_PINNED: &str = "이 창은 앞에 두지 못했습니다. 관리자 권한으로 실행한 창은 앞에 둘 수 없습니다.";
const NOT_RELEASED: &str = "이 창은 해제하지 못했습니다. 관리자 권한으로 실행한 창은 바꿀 수 없습니다.";
const NOT_RAISED: &str = "이 창을 앞으로 가져오지 못했습니다.";
const NOT_OURS: &str = "앞에 둔 창만 칸에 넣을 수 있습니다.";
const BAD_CELL: &str = "그 칸은 없습니다.";
const NOT_PLACED: &str = "이 창을 그 칸에 넣지 못했습니다.";
const CELL_TAKEN: &str = "그 칸에는 이미 앞에 둔 창이 있습니다. 해제한 뒤 넣으세요.";
const SOME_LEFT: &str = "일부 창은 해제하지 못했습니다.";
const WRONG_WINDOW: &str = "이 창에서는 바꿀 수 없습니다.";
/// 이름을 눌러 창을 앞에 보인 직후에는 패널이 그 창을 가리지 않는다.
const YIELD_FRESH_MS: u64 = 1500;

static YIELD_RAW: AtomicIsize = AtomicIsize::new(0);
static YIELD_AT: AtomicU64 = AtomicU64::new(0);

fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|span| span.as_millis() as u64)
        .unwrap_or(0)
}

pub fn begin_yield(raw: isize) {
    YIELD_RAW.store(raw, Ordering::SeqCst);
    YIELD_AT.store(unix_ms().max(1), Ordering::SeqCst);
}

pub fn end_yield() {
    YIELD_AT.store(0, Ordering::SeqCst);
    YIELD_RAW.store(0, Ordering::SeqCst);
}

pub fn panel_is_yielding() -> bool {
    YIELD_AT.load(Ordering::SeqCst) != 0
}

pub fn yield_is_fresh() -> bool {
    let at = YIELD_AT.load(Ordering::SeqCst);
    at != 0 && unix_ms().saturating_sub(at) < YIELD_FRESH_MS
}

pub fn yielded_raw() -> isize {
    YIELD_RAW.load(Ordering::SeqCst)
}

const MAX_ROWS: usize = 60;
const MAX_TITLE: usize = 120;
/// 바탕화면과 작업 표시줄의 창 이름.
const SHELL_CLASSES: [&str; 4] = ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd"];

/// 목록에 넣을지 판단할 때 보는 창의 겉모습.
#[derive(Clone)]
pub struct WindowFace {
    pub visible: bool,
    /// 런처 자신의 창.
    pub own: bool,
    pub tool: bool,
    /// 작업 표시줄에 올리라고 표시한 창.
    pub app: bool,
    pub owned: bool,
    /// Windows가 숨겨 둔 창(다른 가상 데스크톱 등).
    pub cloaked: bool,
    pub class: String,
    pub title: String,
}

pub fn listable(face: &WindowFace) -> bool {
    face.visible
        && !face.own
        && !face.cloaked
        && !clip_title(&face.title).is_empty()
        && (face.app || (!face.tool && !face.owned))
        && !SHELL_CLASSES.contains(&face.class.as_str())
}

pub fn clip_title(raw: &str) -> String {
    let words: Vec<&str> = raw
        .split(|ch: char| ch.is_whitespace() || ch.is_control())
        .filter(|word| !word.is_empty())
        .collect();
    words.join(" ").chars().take(MAX_TITLE).collect()
}

const WORD_W: i32 = crate::pin_badge::BADGE_W as i32;
const WORD_H: i32 = crate::pin_badge::BADGE_H as i32;
/// 창을 따라가는 간격. Windows 타이머가 보통 한 프레임으로 지키는 값이다.
pub const FOLLOW_MS: u32 = 16;
pub fn word_for(state: PinState) -> &'static str {
    match state {
        PinState::Free => "앞에",
        PinState::Ours | PinState::Other => "해제",
    }
}

/// 창 안쪽에 글자를 둘 자리. 패널과 겹치거나 창 밖으로 나가면 다른 모서리를 보고, 없으면 두지 않는다.
pub fn word_corner(
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    block: Option<(i32, i32, i32, i32)>,
) -> Option<(i32, i32)> {
    word_corner_clear(left, top, right, bottom, block, &[])
}

/// 앞에 있는 창과 겹치는 자리는 두지 않는다. `covers`에는 이 창보다 앞에 있는 칸만 넣는다.
pub fn word_corner_clear(
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    block: Option<(i32, i32, i32, i32)>,
    covers: &[Spot],
) -> Option<(i32, i32)> {
    let spots = [
        (right - WORD_W - 8, top + 32),
        (left + 8, top + 32),
        (right - WORD_W - 8, top + 8),
        (left + 8, top + 8),
        (right - WORD_W - 8, bottom - WORD_H - 8),
        (left + 8, bottom - WORD_H - 8),
    ];
    spots.into_iter().find(|(x, y)| {
        *x >= left
            && *y >= top
            && *x + WORD_W <= right
            && *y + WORD_H <= bottom
            && !word_hits(*x, *y, block)
            && covers.iter().all(|cover| !word_hits(*x, *y, Some((cover.left, cover.top, cover.right, cover.bottom))))
    })
}

fn word_hits(x: i32, y: i32, block: Option<(i32, i32, i32, i32)>) -> bool {
    let Some((left, top, right, bottom)) = block else {
        return false;
    };
    x < right && x + WORD_W > left && y < bottom && y + WORD_H > top
}

/// 화면 픽셀 사각형. 오른쪽·아래는 포함하지 않는다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Spot {
    fn width(self) -> i32 {
        self.right.saturating_sub(self.left)
    }

    fn height(self) -> i32 {
        self.bottom.saturating_sub(self.top)
    }

    fn hits(self, other: Self) -> bool {
        self.left < other.right && other.left < self.right && self.top < other.bottom && other.top < self.bottom
    }

    fn area(self) -> i64 {
        i64::from(self.width()) * i64::from(self.height())
    }
}

/// 작업 사각형을 12칸으로 나눈 자리. 오른쪽·아래 숫자는 포함하지 않는다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AreaCell {
    pub left: u8,
    pub top: u8,
    pub right: u8,
    pub bottom: u8,
    pub parts: u8,
}

const fn piece(left: u8, top: u8, right: u8, bottom: u8) -> AreaCell {
    AreaCell { left, top, right, bottom, parts: 12 }
}

const FOUR: [AreaCell; 4] = [
    piece(0, 0, 6, 6),
    piece(6, 0, 12, 6),
    piece(0, 6, 6, 12),
    piece(6, 6, 12, 12),
];
const EIGHT: [AreaCell; 8] = [
    piece(0, 0, 3, 6),
    piece(3, 0, 6, 6),
    piece(6, 0, 9, 6),
    piece(9, 0, 12, 6),
    piece(0, 6, 3, 12),
    piece(3, 6, 6, 12),
    piece(6, 6, 9, 12),
    piece(9, 6, 12, 12),
];
const SIX: [AreaCell; 6] = [
    piece(0, 0, 4, 6),
    piece(4, 0, 8, 6),
    piece(8, 0, 12, 6),
    piece(0, 6, 4, 12),
    piece(4, 6, 8, 12),
    piece(8, 6, 12, 12),
];
const THREE: [AreaCell; 3] = [piece(0, 0, 4, 12), piece(4, 0, 8, 12), piece(8, 0, 12, 12)];
const LEFT_LONG: [AreaCell; 3] = [piece(0, 0, 6, 12), piece(6, 0, 9, 12), piece(9, 0, 12, 12)];
const RIGHT_PAIR: [AreaCell; 3] = [piece(0, 0, 6, 12), piece(6, 0, 12, 6), piece(6, 6, 12, 12)];
const TOP_LONG: [AreaCell; 3] = [piece(0, 0, 12, 6), piece(0, 6, 6, 12), piece(6, 6, 12, 12)];
const LEFT_NARROW: [AreaCell; 3] = [piece(0, 0, 4, 12), piece(4, 0, 12, 6), piece(4, 6, 12, 12)];

pub fn area_cells(kind: u8) -> &'static [AreaCell] {
    match kind {
        0 => &FOUR,
        1 => &EIGHT,
        2 => &SIX,
        3 => &THREE,
        4 => &LEFT_LONG,
        5 => &RIGHT_PAIR,
        6 => &TOP_LONG,
        7 => &LEFT_NARROW,
        _ => &[],
    }
}

/// 작업 사각형 위의 칸. 마지막 변은 남는 픽셀을 받아 칸 사이가 비지 않는다.
pub fn area_spot(work: Spot, cell: AreaCell) -> Option<Spot> {
    if cell.parts == 0 || cell.left >= cell.right || cell.top >= cell.bottom {
        return None;
    }
    if cell.right > cell.parts || cell.bottom > cell.parts {
        return None;
    }
    let width = work.width();
    let height = work.height();
    if width <= 0 || height <= 0 {
        return None;
    }
    let parts = i32::from(cell.parts);
    let along = |start: i32, span: i32, at: u8, end: bool| {
        if end {
            start.saturating_add(span)
        } else {
            start + (span * i32::from(at)) / parts
        }
    };
    let left = along(work.left, width, cell.left, false);
    let top = along(work.top, height, cell.top, false);
    let right = along(work.left, width, cell.right, cell.right == cell.parts);
    let bottom = along(work.top, height, cell.bottom, cell.bottom == cell.parts);
    (right > left && bottom > top).then_some(Spot { left, top, right, bottom })
}

/// 크기는 유지한 채 작업 사각형 안으로 민다. 작업 사각형보다 크면 왼쪽 위를 맞춘다.
pub fn shift_inside(work: Spot, born: Spot) -> Spot {
    let width = born.width();
    let height = born.height();
    let mut left = born.left;
    let mut top = born.top;
    if left < work.left {
        left = work.left;
    }
    if top < work.top {
        top = work.top;
    }
    if left.saturating_add(width) > work.right {
        left = work.right.saturating_sub(width);
    }
    if top.saturating_add(height) > work.bottom {
        top = work.bottom.saturating_sub(height);
    }
    if width > work.width() {
        left = work.left;
    }
    if height > work.height() {
        top = work.top;
    }
    Spot {
        left,
        top,
        right: left.saturating_add(width),
        bottom: top.saturating_add(height),
    }
}

const BESIDE_GAP: i32 = 8;
const BESIDE_MIN_W: i32 = 320;
const BESIDE_MIN_H: i32 = 240;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Band {
    Left,
    Right,
    Above,
    Below,
}

/// 고정 칸과 겹치는 새 창을, 같은 작업 영역에서 고정 칸과 겹치지 않는 자리로 옮긴다.
/// 겹치지 않거나 빈 칸이 최소 크기보다 좁으면 `None`이다. 고정 칸은 바꾸지 않는다.
pub fn beside_spot(work: Spot, pins: &[Spot], born: Spot) -> Option<Spot> {
    if pins.is_empty() || !pins.iter().any(|pin| pin.hits(born)) {
        return None;
    }
    let obstacles: Vec<Spot> = pins.iter().copied().filter(|pin| pin.hits(work)).collect();
    if obstacles.is_empty() {
        return None;
    }
    let mut best: Option<(u8, i64, Spot)> = None;
    for (index, obstacle) in obstacles.iter().enumerate() {
        for band in [Band::Left, Band::Right, Band::Above, Band::Below] {
            let open = clip_band(side_band(work, *obstacle, band), band, &obstacles, index);
            let Some(placed) = fit_band(open, born, band) else {
                continue;
            };
            if !inside(work, placed) || obstacles.iter().any(|pin| pin.hits(placed)) {
                continue;
            }
            let whole = u8::from(placed.width() == born.width() && placed.height() == born.height());
            let side = u8::from(matches!(band, Band::Left | Band::Right));
            let rank = whole * 2 + side;
            let score = placed.area();
            let take = best.is_none_or(|(kept, wide, _)| rank > kept || (rank == kept && score > wide));
            if take {
                best = Some((rank, score, placed));
            }
        }
    }
    best.map(|(_, _, spot)| spot)
}

fn side_band(work: Spot, obstacle: Spot, band: Band) -> Spot {
    match band {
        Band::Left => Spot {
            left: work.left,
            top: work.top,
            right: obstacle.left - BESIDE_GAP,
            bottom: work.bottom,
        },
        Band::Right => Spot {
            left: obstacle.right + BESIDE_GAP,
            top: work.top,
            right: work.right,
            bottom: work.bottom,
        },
        Band::Above => Spot {
            left: work.left,
            top: work.top,
            right: work.right,
            bottom: obstacle.top - BESIDE_GAP,
        },
        Band::Below => Spot {
            left: work.left,
            top: obstacle.bottom + BESIDE_GAP,
            right: work.right,
            bottom: work.bottom,
        },
    }
}

fn clip_band(mut band: Spot, edge: Band, obstacles: &[Spot], skip: usize) -> Spot {
    for (index, other) in obstacles.iter().enumerate() {
        if index == skip {
            continue;
        }
        match edge {
            Band::Left | Band::Right => {
                if other.top >= band.bottom || other.bottom <= band.top {
                    continue;
                }
                if edge == Band::Right && other.left > band.left && other.left < band.right {
                    band.right = other.left - BESIDE_GAP;
                }
                if edge == Band::Left && other.right < band.right && other.right > band.left {
                    band.left = other.right + BESIDE_GAP;
                }
            }
            Band::Above | Band::Below => {
                if other.left >= band.right || other.right <= band.left {
                    continue;
                }
                if edge == Band::Below && other.top > band.top && other.top < band.bottom {
                    band.bottom = other.top - BESIDE_GAP;
                }
                if edge == Band::Above && other.bottom < band.bottom && other.bottom > band.top {
                    band.top = other.bottom + BESIDE_GAP;
                }
            }
        }
    }
    band
}

fn fit_band(band: Spot, born: Spot, edge: Band) -> Option<Spot> {
    if band.width() < BESIDE_MIN_W || band.height() < BESIDE_MIN_H {
        return None;
    }
    let width = born.width().min(band.width());
    let height = born.height().min(band.height());
    if width < BESIDE_MIN_W || height < BESIDE_MIN_H {
        return None;
    }
    let (left, top) = match edge {
        Band::Left => (band.right - width, band.top + (band.height() - height) / 2),
        Band::Right => (band.left, band.top + (band.height() - height) / 2),
        Band::Above => (band.left + (band.width() - width) / 2, band.bottom - height),
        Band::Below => (band.left + (band.width() - width) / 2, band.top),
    };
    let placed = Spot {
        left,
        top,
        right: left + width,
        bottom: top + height,
    };
    inside(band, placed).then_some(placed)
}

fn inside(outer: Spot, inner: Spot) -> bool {
    inner.left >= outer.left && inner.top >= outer.top && inner.right <= outer.right && inner.bottom <= outer.bottom
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PinState {
    Free,
    /// 런처가 항상 위로 둔 창.
    Ours,
    /// 다른 곳에서 항상 위로 둔 창.
    Other,
}

#[derive(Clone, Copy)]
pub struct Seen {
    pub hwnd: isize,
    pub pid: u32,
    pub topmost: bool,
}

struct Entry {
    id: String,
    hwnd: isize,
    pid: u32,
    ours: bool,
    /// 앞에 둔 창이 들어간 배치와 칸. 해제하면 비운다.
    seat: Option<(u8, u8)>,
}

#[derive(Default)]
struct Held {
    next: u64,
    entries: Vec<Entry>,
}

/// 화면에 넘긴 id와 실제 창을 잇는 장부. 메모리에만 둔다.
/// 잠금을 쥔 채 다른 창에 메시지를 보내는 호출(SetWindowPos 등)을 하지 않는다.
#[derive(Default)]
pub struct PinBook(Mutex<Held>);

impl PinBook {
    pub fn new() -> Self {
        Self::default()
    }

    fn held(&self) -> MutexGuard<'_, Held> {
        self.0.lock().unwrap_or_else(|broken| broken.into_inner())
    }

    /// 새로 읽은 창 목록에 맞춘다. `alive`는 같은 프로세스의 창이 남아 있으면 항상 위 여부를 준다.
    /// 반환 순서는 `listed`와 같다.
    pub fn reconcile(
        &self,
        listed: &[Seen],
        alive: impl Fn(isize, u32) -> Option<bool>,
    ) -> Vec<(String, PinState)> {
        let mut held = self.held();
        let mut before = std::mem::take(&mut held.entries);
        let mut rows = Vec::with_capacity(listed.len());
        for window in listed {
            let found = before
                .iter()
                .position(|entry| entry.hwnd == window.hwnd && entry.pid == window.pid);
            let mut entry = match found {
                Some(index) => before.swap_remove(index),
                None => {
                    held.next += 1;
                    Entry {
                        id: format!("w{}", held.next),
                        hwnd: window.hwnd,
                        pid: window.pid,
                        ours: false,
                        seat: None,
                    }
                }
            };
            entry.ours &= window.topmost;
            if !entry.ours {
                entry.seat = None;
            }
            let state = if entry.ours {
                PinState::Ours
            } else if window.topmost {
                PinState::Other
            } else {
                PinState::Free
            };
            rows.push((entry.id.clone(), state));
            held.entries.push(entry);
        }
        // 트레이나 다른 가상 데스크톱으로 숨은 우리 고정 창은 나중에 풀 수 있게 남긴다.
        held.entries.extend(
            before
                .into_iter()
                .filter(|entry| entry.ours && alive(entry.hwnd, entry.pid) == Some(true)),
        );
        rows
    }

    pub fn target(&self, id: &str) -> Option<(isize, u32)> {
        self.held()
            .entries
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| (entry.hwnd, entry.pid))
    }

    pub fn mark(&self, id: &str, ours: bool) {
        if let Some(entry) = self.held().entries.iter_mut().find(|entry| entry.id == id) {
            entry.ours = ours;
            if !ours {
                entry.seat = None;
            }
        }
    }

    pub fn seat_of(&self, id: &str) -> Option<(u8, u8)> {
        self.held()
            .entries
            .iter()
            .find(|entry| entry.id == id && entry.ours)
            .and_then(|entry| entry.seat)
    }

    pub fn seat_taken(&self, id: &str, kind: u8, index: u8) -> bool {
        self.held().entries.iter().any(|entry| {
            entry.ours && entry.id != id && entry.seat == Some((kind, index))
        })
    }

    pub fn claim_seat(&self, id: &str, kind: u8, index: u8) {
        if let Some(entry) = self.held().entries.iter_mut().find(|entry| entry.id == id && entry.ours) {
            entry.seat = Some((kind, index));
        }
    }

    pub fn ours_id(&self, id: &str) -> bool {
        self.held().entries.iter().any(|entry| entry.id == id && entry.ours)
    }

    pub fn ours(&self) -> Vec<(isize, u32)> {
        self.held()
            .entries
            .iter()
            .filter(|entry| entry.ours)
            .map(|entry| (entry.hwnd, entry.pid))
            .collect()
    }

    fn disown(&self, hwnd: isize, pid: u32) {
        for entry in self.held().entries.iter_mut() {
            if entry.hwnd == hwnd && entry.pid == pid {
                entry.ours = false;
                entry.seat = None;
            }
        }
    }

    pub fn holding_with(&self, alive: impl Fn(isize, u32) -> Option<bool>) -> bool {
        self.ours()
            .into_iter()
            .any(|(hwnd, pid)| alive(hwnd, pid) == Some(true))
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PinRow {
    id: String,
    title: String,
    app: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    icon_image: Option<String>,
    state: PinState,
    #[serde(skip_serializing_if = "Option::is_none")]
    area_kind: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    area_index: Option<u8>,
}

#[derive(Serialize)]
pub struct PinBoard {
    rows: Vec<PinRow>,
    /// 목록에 보이지 않는 창까지 포함해, 런처가 고정한 창이 남아 있는지.
    holding: bool,
}

#[tauri::command]
pub fn list_pin_windows(
    app: AppHandle,
    window: WebviewWindow,
    book: State<'_, PinBook>,
) -> Result<PinBoard, String> {
    if window.label() != "main" {
        return Err(WRONG_WINDOW.into());
    }
    let board = native::board(&book);
    crate::hold_panel_above(&app);
    Ok(board)
}

#[tauri::command(async)]
pub fn set_window_pin(
    app: AppHandle,
    window: WebviewWindow,
    book: State<'_, PinBook>,
    id: String,
    pinned: bool,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err(WRONG_WINDOW.into());
    }
    end_yield();
    let done = native::apply_pin(&book, &id, pinned);
    crate::hold_panel_above(&app);
    native::sync_beside(&app);
    done
}

#[tauri::command(async)]
pub fn release_window_pins(
    app: AppHandle,
    window: WebviewWindow,
    book: State<'_, PinBook>,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err(WRONG_WINDOW.into());
    }
    end_yield();
    let done = native::release_ours(&book);
    crate::hold_panel_above(&app);
    native::sync_beside(&app);
    done
}

/// 목록에서 고른 창을 앞으로 가져온다. 항상 위와 크기는 바꾸지 않는다.
#[tauri::command(async)]
pub fn reveal_pin_window(
    app: AppHandle,
    window: WebviewWindow,
    book: State<'_, PinBook>,
    id: String,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err(WRONG_WINDOW.into());
    }
    let done = native::reveal(&book, &id);
    if done.is_ok() {
        if let Some((raw, _)) = book.target(&id) {
            begin_yield(raw);
            crate::yield_panel_behind(&app);
            return done;
        }
    }
    crate::hold_panel_above(&app);
    done
}

/// 앞에 둔 창을 고른 칸과 같은 자리·크기로 둔다. 비어 있는 칸만 넣고 항상 위는 바꾸지 않는다.
#[tauri::command(async)]
pub fn place_pin_area(
    app: AppHandle,
    window: WebviewWindow,
    book: State<'_, PinBook>,
    id: String,
    kind: u8,
    index: u8,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err(WRONG_WINDOW.into());
    }
    let done = native::place_area(&book, &id, kind, index);
    if done.is_ok() {
        if let Some((raw, _)) = book.target(&id) {
            begin_yield(raw);
            crate::yield_panel_behind(&app);
            return done;
        }
    }
    crate::hold_panel_above(&app);
    done
}

#[tauri::command]
pub fn place_pin_words(
    app: AppHandle,
    window: WebviewWindow,
    book: State<'_, PinBook>,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err(WRONG_WINDOW.into());
    }
    native::remember_host(&app);
    let avoid = native::panel_box(&window);
    let owner = native::panel_raw(&window);
    let spots = native::word_spots(&book, avoid);
    let token = native::bump_wave();
    app.run_on_main_thread(move || {
        if native::wave_is(token) {
            native::show_words(owner, spots);
        }
    })
    .map_err(|_| "떠 있는 창에 글자를 두지 못했습니다.".to_string())
}

#[tauri::command]
pub fn clear_pin_words(app: AppHandle, window: WebviewWindow) -> Result<(), String> {
    if window.label() != "main" {
        return Err(WRONG_WINDOW.into());
    }
    dismiss_pin_words(&app);
    Ok(())
}

pub fn dismiss_pin_words(app: &AppHandle) {
    let token = native::bump_wave();
    let app = app.clone();
    let _ = app.run_on_main_thread(move || {
        if native::wave_is(token) {
            native::drop_words();
        }
    });
}

pub fn dismiss_pin_words_now() {
    let _ = native::bump_wave();
    native::drop_words();
}

/// 단추 모양을 화면 스킨에 맞춘다.
#[tauri::command]
pub fn set_pin_skin(app: tauri::AppHandle, skin: String) {
    let index = crate::pin_badge::skin_index(&skin);
    let _ = app.run_on_main_thread(move || {
        #[cfg(windows)]
        {
            native::set_skin(index);
            native::redraw_words();
        }
        #[cfg(not(windows))]
        let _ = index;
    });
}

#[cfg(windows)]
mod native {
    use std::collections::HashMap;
    use std::ffi::c_void;
    use std::mem::size_of;
    use std::path::PathBuf;

    use windows::core::{BOOL, PWSTR};
    use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CallWindowProcW, CreateWindowExW, DefWindowProcW, DestroyWindow, EnumWindows, GetClassNameW,
        GetWindow, GetWindowLongPtrW, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId,
        IsHungAppWindow, IsIconic, IsWindow, IsWindowVisible, SetForegroundWindow, SetWindowLongPtrW,
        SetWindowPos,
        IsZoomed, KillTimer, SetTimer, SetWindowTextW, ShowWindow, GWL_EXSTYLE, GW_OWNER,
        GWLP_WNDPROC, HWND_NOTOPMOST, HWND_TOPMOST, MA_NOACTIVATE, SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE,
        WS_EX_TRANSPARENT,
        SWP_NOMOVE, SWP_NOSIZE, SWP_NOOWNERZORDER, SWP_NOZORDER, SWP_SHOWWINDOW, SW_HIDE, SW_RESTORE,
        WM_ERASEBKGND, WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_PAINT, WNDPROC, WS_EX_APPWINDOW,
        WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
    };
    use windows::Win32::Graphics::Gdi::{
        BeginPaint, DrawTextW, EndPaint, EnumDisplayMonitors, GetMonitorInfoW,
        MonitorFromWindow, SelectObject, SetBkMode, SetTextColor,
        DT_CENTER, DT_SINGLELINE, DT_VCENTER, HDC, HMONITOR,
        MONITOR_DEFAULTTONEAREST, MONITORINFO, PAINTSTRUCT, TRANSPARENT,
    };

    use super::*;

    fn handle(raw: isize) -> HWND {
        HWND(raw as *mut c_void)
    }

    pub fn is_topmost(raw: isize) -> bool {
        let style = unsafe { GetWindowLongPtrW(handle(raw), GWL_EXSTYLE) };
        style & WS_EX_TOPMOST.0 as isize != 0
    }

    pub fn alive(raw: isize, pid: u32) -> Option<bool> {
        let hwnd = handle(raw);
        if !unsafe { IsWindow(Some(hwnd)) }.as_bool() {
            return None;
        }
        let mut owner = 0_u32;
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut owner)) };
        (owner == pid).then(|| is_topmost(raw))
    }

    /// 위치와 크기, 초점은 바꾸지 않는다. `wait`이면 실제로 적용됐는지까지 확인한다.
    pub fn set_topmost(raw: isize, on: bool, wait: bool) -> bool {
        let mut flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
        if !wait {
            flags |= SWP_ASYNCWINDOWPOS;
        }
        let place = |band| unsafe { SetWindowPos(handle(raw), Some(band), 0, 0, 0, 0, flags) }.is_ok();
        let mut sent = place(if on { HWND_TOPMOST } else { HWND_NOTOPMOST });
        if sent && wait && on && !is_topmost(raw) {
            // Windows가 성공으로 답하고도 올리지 않을 때가 있다. 한 번 내렸다가 다시 올리면 적용된다.
            sent = place(HWND_NOTOPMOST) && place(HWND_TOPMOST);
        }
        sent && (!wait || is_topmost(raw) == on)
    }

    /// 이미 항상 위인 창들 가운데 맨 앞으로 올린다.
    pub fn raise(raw: isize) {
        let _ = set_topmost(raw, true, false);
    }

    /// 항상 위였던 창은 그 표시를 유지한 채 앞으로 둔다. 아닌 창은 같은 층의 앞으로 둔다.
    fn bring_front(raw: isize) -> bool {
        let was_top = is_topmost(raw);
        let sent = if was_top {
            unsafe {
                SetWindowPos(
                    handle(raw),
                    Some(HWND_TOPMOST),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                )
            }
            .is_ok()
        } else {
            unsafe { SetWindowPos(handle(raw), None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE) }.is_ok()
        };
        if sent {
            let _ = unsafe { SetForegroundWindow(handle(raw)) };
        }
        sent && (!was_top || is_topmost(raw))
    }

    /// 항상 위가 아닌 창만 다시 앞으로 둔다. 앞에 둔 창의 항상 위는 건드리지 않는다.
    pub fn keep_plain_in_front(raw: isize) {
        if raw == 0 || is_topmost(raw) {
            return;
        }
        let _ = unsafe {
            SetWindowPos(
                handle(raw),
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            )
        };
    }

    /// 항상 위 표시는 바꾸지 않고, 같은 층에서 앞으로 둔다.
    pub fn reveal(book: &PinBook, id: &str) -> Result<(), String> {
        let (raw, pid) = book.target(id).ok_or(CLOSED)?;
        if alive(raw, pid).is_none() {
            return Err(CLOSED.into());
        }
        if hung(raw) {
            return Err(HUNG.into());
        }
        if unsafe { IsIconic(handle(raw)) }.as_bool() {
            let _ = unsafe { ShowWindow(handle(raw), SW_RESTORE) };
        }
        if let (Some(born), Some(work)) = (window_spot(raw), union_work()) {
            let next = shift_inside(work, born);
            if next.left != born.left || next.top != born.top {
                let moved = unsafe {
                    SetWindowPos(
                        handle(raw),
                        None,
                        next.left,
                        next.top,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                    )
                }
                .is_ok();
                if !moved {
                    return Err(NOT_RAISED.into());
                }
            }
        }
        // 삽입 위치가 없으면 그 층의 맨 앞이다. 항상 위 창은 항상 위 층 안에서만 앞으로 간다.
        if !bring_front(raw) {
            return Err(NOT_RAISED.into());
        }
        Ok(())
    }

    /// 앞에 둔 창만 빈 칸을 채운다. 항상 위는 바꾸지 않는다.
    pub fn place_area(book: &PinBook, id: &str, kind: u8, index: u8) -> Result<(), String> {
        let (raw, pid) = book.target(id).ok_or(CLOSED)?;
        if alive(raw, pid).is_none() {
            return Err(CLOSED.into());
        }
        if !book.ours_id(id) {
            return Err(NOT_OURS.into());
        }
        if book.seat_taken(id, kind, index) {
            return Err(CELL_TAKEN.into());
        }
        if hung(raw) {
            return Err(HUNG.into());
        }
        let cell = area_cells(kind).get(usize::from(index)).copied().ok_or(BAD_CELL)?;
        let was_top = is_topmost(raw);
        if unsafe { IsIconic(handle(raw)) }.as_bool() || unsafe { IsZoomed(handle(raw)) }.as_bool() {
            let _ = unsafe { ShowWindow(handle(raw), SW_RESTORE) };
        }
        let work = union_work().ok_or(NOT_PLACED)?;
        let spot = area_spot(work, cell).ok_or(BAD_CELL)?;
        let sent = unsafe {
            SetWindowPos(
                handle(raw),
                None,
                spot.left,
                spot.top,
                spot.width(),
                spot.height(),
                SWP_NOZORDER | SWP_NOACTIVATE,
            )
        }
        .is_ok();
        if !sent {
            return Err(NOT_PLACED.into());
        }
        // 크기를 바꾸면 항상 위가 빠질 수 있다. 앞에 둔 창은 다시 둔다.
        if was_top && !set_topmost(raw, true, true) {
            return Err(NOT_PLACED.into());
        }
        if !bring_front(raw) {
            return Err(NOT_PLACED.into());
        }
        book.claim_seat(id, kind, index);
        Ok(())
    }

    impl PinBook {
        /// 우리가 고정한 창 가운데 아직 남아 있는 것이 있는지.
        pub fn holding(&self) -> bool {
            self.holding_with(alive)
        }
    }

    /// 런처가 끝날 때 부른다. 응답 없는 창 때문에 종료가 멈추지 않게 기다리지 않는다.
    pub fn release_all_on_exit(book: &PinBook) {
        BESIDE_STOP.store(true, Ordering::SeqCst);
        for (raw, pid) in book.ours() {
            if alive(raw, pid) == Some(true) {
                let _ = set_topmost(raw, false, false);
            }
        }
    }

    fn hung(raw: isize) -> bool {
        unsafe { IsHungAppWindow(handle(raw)) }.as_bool()
    }

    pub fn apply_pin(book: &PinBook, id: &str, pinned: bool) -> Result<(), String> {
        let (raw, pid) = book.target(id).ok_or(CLOSED)?;
        let Some(was_topmost) = alive(raw, pid) else {
            return Err(CLOSED.into());
        };
        if hung(raw) {
            return Err(HUNG.into());
        }
        if pinned && unsafe { IsIconic(handle(raw)) }.as_bool() {
            // 최대화했다가 줄인 창은 최대화로 돌아온다. 응답 없는 창은 위에서 걸렀으므로 끝날 때까지 기다린다.
            let _ = unsafe { ShowWindow(handle(raw), SW_RESTORE) };
        }
        if !set_topmost(raw, pinned, true) {
            return Err(if pinned { NOT_PINNED } else { NOT_RELEASED }.into());
        }
        // 이미 다른 곳에서 항상 위였던 창은 우리 것으로 가져오지 않는다.
        if !(pinned && was_topmost) {
            book.mark(id, pinned);
        }
        Ok(())
    }

    pub fn release_ours(book: &PinBook) -> Result<(), String> {
        let mut left = false;
        for (raw, pid) in book.ours() {
            if alive(raw, pid) != Some(true) {
                book.disown(raw, pid);
            } else if !hung(raw) && set_topmost(raw, false, true) {
                book.disown(raw, pid);
            } else {
                left = true;
            }
        }
        if left {
            Err(SOME_LEFT.into())
        } else {
            Ok(())
        }
    }

    use std::sync::atomic::AtomicBool as BesideFlag;
    use std::time::Duration;

    static BESIDE_RUN: BesideFlag = BesideFlag::new(false);
    static BESIDE_STOP: BesideFlag = BesideFlag::new(false);

    struct Fresh {
        raw: isize,
        spot: Spot,
        waits: u8,
        done: bool,
    }

    /// 고정이 남아 있으면 새 창 자리를 보고, 없으면 그 살펴보기를 멈춘다.
    pub fn sync_beside(app: &AppHandle) {
        if !app.state::<PinBook>().holding() {
            BESIDE_STOP.store(true, Ordering::SeqCst);
            return;
        }
        BESIDE_STOP.store(false, Ordering::SeqCst);
        if BESIDE_RUN
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return;
        }
        let app = app.clone();
        std::thread::spawn(move || {
            let mut seen = Vec::new();
            let mut fresh = Vec::new();
            note_open_windows(&mut seen);
            while !BESIDE_STOP.load(Ordering::SeqCst) {
                let book = app.state::<PinBook>();
                if !book.holding() {
                    break;
                }
                let held = book.ours();
                drop(book);
                let pins = pin_spots(&held);
                for (raw, _) in &held {
                    remember(&mut seen, *raw);
                }
                pass_new_windows(&app, &pins, &mut seen, &mut fresh);
                for _ in 0..8 {
                    if BESIDE_STOP.load(Ordering::SeqCst) {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
            }
            BESIDE_RUN.store(false, Ordering::SeqCst);
            if !BESIDE_STOP.load(Ordering::SeqCst) && app.state::<PinBook>().holding() {
                sync_beside(&app);
            }
        });
    }

    fn note_open_windows(seen: &mut Vec<isize>) {
        for raw in top_windows() {
            if look(raw).is_some_and(|(face, _)| listable(&face)) {
                remember(seen, raw);
            }
        }
    }

    fn pin_spots(held: &[(isize, u32)]) -> Vec<Spot> {
        let mut spots = Vec::new();
        for (raw, pid) in held {
            if alive(*raw, *pid) != Some(true) || unsafe { IsIconic(handle(*raw)) }.as_bool() {
                continue;
            }
            if let Some(spot) = window_spot(*raw) {
                spots.push(spot);
            }
        }
        spots
    }

    fn pass_new_windows(app: &AppHandle, pins: &[Spot], seen: &mut Vec<isize>, fresh: &mut Vec<Fresh>) {
        if pins.is_empty() {
            return;
        }
        let mut born = Vec::new();
        for raw in top_windows() {
            if born.len() >= 200 || seen.contains(&raw) {
                continue;
            }
            let Some((face, _)) = look(raw) else {
                continue;
            };
            if !listable(&face) {
                if clip_title(&face.title).is_empty() && !face.tool && !face.owned && !face.cloaked {
                    continue;
                }
                remember(seen, raw);
                continue;
            }
            let hwnd = handle(raw);
            if unsafe { IsIconic(hwnd) }.as_bool() {
                continue;
            }
            if unsafe { IsHungAppWindow(hwnd) }.as_bool() || unsafe { IsZoomed(hwnd) }.as_bool() {
                remember(seen, raw);
                continue;
            }
            let Some(spot) = window_spot(raw) else {
                continue;
            };
            born.push((raw, spot));
        }
        fresh.retain(|item| born.iter().any(|(raw, _)| *raw == item.raw));
        for (raw, spot) in born {
            if let Some(item) = fresh.iter_mut().find(|item| item.raw == raw) {
                let stable = (item.spot.left - spot.left).abs() < 24
                    && (item.spot.top - spot.top).abs() < 24
                    && (item.spot.width() - spot.width()).abs() < 24
                    && (item.spot.height() - spot.height()).abs() < 24;
                item.spot = spot;
                item.waits = item.waits.saturating_add(1);
                if (stable && item.waits >= 1) || item.waits >= 4 {
                    settle_once(app, raw, spot, pins);
                    remember(seen, raw);
                    item.done = true;
                }
            } else if fresh.len() < 32 {
                fresh.push(Fresh { raw, spot, waits: 0, done: false });
            } else {
                settle_once(app, raw, spot, pins);
                remember(seen, raw);
            }
        }
        fresh.retain(|item| !item.done);
        if seen.len() > 256 {
            seen.retain(|raw| unsafe { IsWindow(Some(handle(*raw))) }.as_bool());
        }
    }

    fn settle_once(app: &AppHandle, raw: isize, born: Spot, pins: &[Spot]) {
        let Some(work) = work_spot(raw) else {
            return;
        };
        let here: Vec<Spot> = pins.iter().copied().filter(|pin| pin.hits(work)).collect();
        let Some(next) = beside_spot(work, &here, born) else {
            return;
        };
        if !app.state::<PinBook>().holding() {
            return;
        }
        let _ = unsafe {
            SetWindowPos(
                handle(raw),
                None,
                next.left,
                next.top,
                next.width(),
                next.height(),
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS,
            )
        };
    }

    fn top_windows() -> Vec<isize> {
        let mut found = Vec::new();
        let _ = unsafe { EnumWindows(Some(take_window), LPARAM(&mut found as *mut Vec<isize> as isize)) };
        found
    }

    fn window_spot(raw: isize) -> Option<Spot> {
        let mut rect = RECT::default();
        unsafe { GetWindowRect(handle(raw), &mut rect) }.ok()?;
        (rect.right > rect.left && rect.bottom > rect.top).then_some(Spot {
            left: rect.left,
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
        })
    }

    fn work_spot(raw: isize) -> Option<Spot> {
        let monitor = unsafe { MonitorFromWindow(handle(raw), MONITOR_DEFAULTTONEAREST) };
        if monitor.is_invalid() {
            return None;
        }
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..MONITORINFO::default()
        };
        unsafe { GetMonitorInfoW(monitor, &mut info) }.ok().ok()?;
        let work = info.rcWork;
        (work.right > work.left && work.bottom > work.top).then_some(Spot {
            left: work.left,
            top: work.top,
            right: work.right,
            bottom: work.bottom,
        })
    }

    /// 모든 모니터의 작업 영역을 감싸는 한 사각형. 듀얼 모니터도 한 화면으로 본다.
    fn union_work() -> Option<Spot> {
        let mut found = WorkBox { spot: None };
        let _ = unsafe {
            EnumDisplayMonitors(
                None,
                None,
                Some(take_work),
                LPARAM(&mut found as *mut WorkBox as isize),
            )
        };
        found.spot
    }

    struct WorkBox {
        spot: Option<Spot>,
    }

    unsafe extern "system" fn take_work(monitor: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
        let Some(found) = (data.0 as *mut WorkBox).as_mut() else {
            return true.into();
        };
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..MONITORINFO::default()
        };
        if !unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
            return true.into();
        }
        let work = info.rcWork;
        if work.right <= work.left || work.bottom <= work.top {
            return true.into();
        }
        let spot = Spot {
            left: work.left,
            top: work.top,
            right: work.right,
            bottom: work.bottom,
        };
        found.spot = Some(match found.spot {
            Some(have) => Spot {
                left: have.left.min(spot.left),
                top: have.top.min(spot.top),
                right: have.right.max(spot.right),
                bottom: have.bottom.max(spot.bottom),
            },
            None => spot,
        });
        true.into()
    }

    fn remember(seen: &mut Vec<isize>, raw: isize) {
        if !seen.contains(&raw) {
            seen.push(raw);
        }
    }

    unsafe extern "system" fn take_window(hwnd: HWND, param: LPARAM) -> BOOL {
        if let Some(found) = (param.0 as *mut Vec<isize>).as_mut() {
            found.push(hwnd.0 as isize);
        }
        true.into()
    }

    /// 목록 대상이면 겉모습과 프로세스 번호를 준다. 런처 자신의 창은 제목도 읽지 않는다.
    fn look(raw: isize) -> Option<(WindowFace, u32)> {
        let hwnd = handle(raw);
        if !unsafe { IsWindowVisible(hwnd) }.as_bool() {
            return None;
        }
        let mut pid = 0_u32;
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
        if pid == 0 || pid == std::process::id() {
            return None;
        }
        let style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
        let owned = unsafe { GetWindow(hwnd, GW_OWNER) }.is_ok_and(|owner| !owner.is_invalid());
        let mut cloaked = 0_u32;
        let asked = unsafe {
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_CLOAKED,
                &mut cloaked as *mut u32 as *mut c_void,
                size_of::<u32>() as u32,
            )
        };
        let mut class = [0_u16; 128];
        let class_len = unsafe { GetClassNameW(hwnd, &mut class) }.max(0) as usize;
        // 다른 프로세스 창의 제목은 그 창에 메시지를 보내지 않고 읽는다.
        let mut title = [0_u16; 512];
        let title_len = unsafe { GetWindowTextW(hwnd, &mut title) }.max(0) as usize;
        let face = WindowFace {
            visible: true,
            own: false,
            tool: style & WS_EX_TOOLWINDOW.0 as isize != 0,
            app: style & WS_EX_APPWINDOW.0 as isize != 0,
            owned,
            cloaked: asked.is_ok() && cloaked != 0,
            class: String::from_utf16_lossy(&class[..class_len]),
            title: String::from_utf16_lossy(&title[..title_len]),
        };
        listable(&face).then_some((face, pid))
    }

    fn program_path(pid: u32) -> Option<PathBuf> {
        let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
        let mut buffer = [0_u16; 1024];
        let mut length = buffer.len() as u32;
        let asked = unsafe {
            QueryFullProcessImageNameW(
                process,
                PROCESS_NAME_WIN32,
                PWSTR(buffer.as_mut_ptr()),
                &mut length,
            )
        };
        let _ = unsafe { CloseHandle(process) };
        asked.ok()?;
        Some(PathBuf::from(String::from_utf16_lossy(&buffer[..length as usize])))
    }

    fn program_name(path: Option<&PathBuf>) -> String {
        match path.and_then(|path| path.file_stem()).and_then(|name| name.to_str()) {
            Some("ApplicationFrameHost") => "Windows 앱".to_string(),
            Some(name) => clip_title(name),
            None => "알 수 없는 프로그램".to_string(),
        }
    }

    pub fn board(book: &PinBook) -> PinBoard {
        let mut found: Vec<isize> = Vec::new();
        let _ = unsafe {
            EnumWindows(Some(take_window), LPARAM(&mut found as *mut Vec<isize> as isize))
        };
        let mut seen = Vec::new();
        let mut titles = Vec::new();
        for raw in found {
            if seen.len() >= MAX_ROWS {
                break;
            }
            if let Some((face, pid)) = look(raw) {
                seen.push(Seen { hwnd: raw, pid, topmost: is_topmost(raw) });
                titles.push(clip_title(&face.title));
            }
        }
        let states = book.reconcile(&seen, alive);
        let mut icons: HashMap<PathBuf, Option<String>> = HashMap::new();
        let rows = states
            .into_iter()
            .zip(seen)
            .zip(titles)
            .map(|(((id, state), window), title)| {
                let path = program_path(window.pid);
                // 네트워크 위치의 실행 파일은 아이콘을 읽지 않는다.
                let icon_image = path
                    .as_ref()
                    .filter(|path| !path.to_string_lossy().starts_with("\\\\"))
                    .and_then(|path| {
                        icons
                            .entry(path.clone())
                            .or_insert_with(|| crate::shell_icon::png_data_url(path))
                            .clone()
                    });
                let (area_kind, area_index) = match state {
                    PinState::Ours => match book.seat_of(&id) {
                        Some((kind, index)) => (Some(kind), Some(index)),
                        None => (None, None),
                    },
                    _ => (None, None),
                };
                PinRow {
                    id,
                    title,
                    app: program_name(path.as_ref()),
                    icon_image,
                    state,
                    area_kind,
                    area_index,
                }
            })
            .collect();
        PinBoard { rows, holding: book.holding() }
    }

    use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, AtomicU8, Ordering};
    use std::sync::{Mutex, OnceLock};

    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::COLORREF;

    const FOLLOW_ID: usize = 1;

    static HOST: OnceLock<AppHandle> = OnceLock::new();
    static WAVE: AtomicU64 = AtomicU64::new(0);
    static BUSY: AtomicBool = AtomicBool::new(false);
    static OWNER: AtomicIsize = AtomicIsize::new(0);
    static FOLLOW_HWND: AtomicIsize = AtomicIsize::new(0);
    static BADGE_SKIN: AtomicU8 = AtomicU8::new(0);
    static WORDS: Mutex<WordBook> = Mutex::new(WordBook { base: 0, rows: Vec::new() });
    /// 앞에 있는 창 칸. 글자 따라가기보다 덜 자주 다시 읽는다.
    const COVER_GAP: u8 = 3;
    static COVER_TICK: AtomicU8 = AtomicU8::new(0);
    static LAYERS: Mutex<Vec<(isize, Option<Spot>)>> = Mutex::new(Vec::new());

    struct WordBook {
        base: isize,
        rows: Vec<WordChip>,
    }

    #[derive(Clone)]
    struct WordChip {
        hwnd: isize,
        id: String,
        pin_on: bool,
        target: isize,
        x: i32,
        y: i32,
        shown: bool,
    }

    #[derive(Clone)]
    pub(super) struct WordSpot {
        id: String,
        pin_on: bool,
        word: String,
        target: isize,
        x: i32,
        y: i32,
    }

    pub fn remember_host(app: &AppHandle) {
        let _ = HOST.set(app.clone());
    }

    pub fn bump_wave() -> u64 {
        WAVE.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub fn wave_is(token: u64) -> bool {
        WAVE.load(Ordering::SeqCst) == token
    }

    pub fn panel_raw(window: &WebviewWindow) -> isize {
        panel_hwnd(window).map(|hwnd| hwnd.0 as isize).unwrap_or(0)
    }

    pub fn panel_box(window: &WebviewWindow) -> Option<(i32, i32, i32, i32)> {
        let hwnd = panel_hwnd(window)?;
        let mut rect = RECT::default();
        unsafe { GetWindowRect(hwnd, &mut rect) }.ok()?;
        Some((rect.left, rect.top, rect.right, rect.bottom))
    }

    fn panel_hwnd(window: &WebviewWindow) -> Option<HWND> {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};

        let handle = window.window_handle().ok()?;
        match handle.as_raw() {
            RawWindowHandle::Win32(raw) => Some(HWND(raw.hwnd.get() as *mut c_void)),
            _ => None,
        }
    }

    pub fn word_spots(book: &PinBook, avoid: Option<(i32, i32, i32, i32)>) -> Vec<WordSpot> {
        let layers = stack_layers();
        *lock_layers() = layers.clone();
        let mut seen = Vec::new();
        let mut corners = Vec::new();
        for (raw, _) in &layers {
            if seen.len() >= MAX_ROWS {
                break;
            }
            let Some((_, pid)) = look(*raw) else {
                continue;
            };
            let corner = open_corner(*raw, &layers, avoid);
            seen.push(Seen { hwnd: *raw, pid, topmost: is_topmost(*raw) });
            corners.push(corner);
        }
        book.reconcile(&seen, alive)
            .into_iter()
            .zip(seen)
            .zip(corners)
            .filter_map(|(((id, state), window), corner)| {
                let (x, y) = corner?;
                Some(WordSpot {
                    id,
                    pin_on: state == PinState::Free,
                    word: word_for(state).to_string(),
                    target: window.hwnd,
                    x,
                    y,
                })
            })
            .collect()
    }

    fn lock_words() -> MutexGuard<'static, WordBook> {
        WORDS.lock().unwrap_or_else(|broken| broken.into_inner())
    }

    fn lock_layers() -> MutexGuard<'static, Vec<(isize, Option<Spot>)>> {
        LAYERS.lock().unwrap_or_else(|broken| broken.into_inner())
    }

    fn badge_hwnds() -> Vec<isize> {
        lock_words().rows.iter().map(|chip| chip.hwnd).collect()
    }

    /// 앞에서 뒤로. 이 글자 창은 빼서 서로 가리지 않게 한다.
    fn stack_layers() -> Vec<(isize, Option<Spot>)> {
        let skip = badge_hwnds();
        let mut found = Vec::new();
        let _ = unsafe { EnumWindows(Some(take_window), LPARAM(&mut found as *mut Vec<isize> as isize)) };
        found
            .into_iter()
            .filter(|raw| !skip.contains(raw))
            .map(|raw| (raw, cover_of(raw)))
            .collect()
    }

    fn layers_for() -> Vec<(isize, Option<Spot>)> {
        let tick = COVER_TICK.fetch_add(1, Ordering::Relaxed);
        let cached = lock_layers().clone();
        if tick % COVER_GAP != 0 && !cached.is_empty() {
            return cached;
        }
        let next = stack_layers();
        *lock_layers() = next.clone();
        next
    }

    /// 보이는 일반 창만 뒤를 가린다. 최소화된 창, 다른 바탕 화면, 바탕화면, 작업 표시줄, 클릭이 통과하는 창은 빼다.
    fn cover_of(raw: isize) -> Option<Spot> {
        let hwnd = handle(raw);
        if !unsafe { IsWindowVisible(hwnd) }.as_bool() || unsafe { IsIconic(hwnd) }.as_bool() {
            return None;
        }
        let style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
        if style & WS_EX_TRANSPARENT.0 as isize != 0 {
            return None;
        }
        let mut cloaked = 0_u32;
        let asked = unsafe {
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_CLOAKED,
                &mut cloaked as *mut u32 as *mut c_void,
                size_of::<u32>() as u32,
            )
        };
        if asked.is_ok() && cloaked != 0 {
            return None;
        }
        let mut class = [0_u16; 128];
        let class_len = unsafe { GetClassNameW(hwnd, &mut class) }.max(0) as usize;
        let name = String::from_utf16_lossy(&class[..class_len]);
        if SHELL_CLASSES.contains(&name.as_str()) {
            return None;
        }
        window_spot(raw)
    }

    fn open_corner(raw: isize, layers: &[(isize, Option<Spot>)], avoid: Option<(i32, i32, i32, i32)>) -> Option<(i32, i32)> {
        let hwnd = handle(raw);
        if unsafe { IsIconic(hwnd) }.as_bool() {
            return None;
        }
        let mut rect = RECT::default();
        if unsafe { GetWindowRect(hwnd, &mut rect) }.is_err() {
            return None;
        }
        let index = layers.iter().position(|(hwnd, _)| *hwnd == raw)?;
        let covers: Vec<Spot> = layers[..index].iter().filter_map(|(_, spot)| *spot).collect();
        if covers.is_empty() {
            word_corner(rect.left, rect.top, rect.right, rect.bottom, avoid)
        } else {
            word_corner_clear(rect.left, rect.top, rect.right, rect.bottom, avoid, &covers)
        }
    }

    pub fn show_words(owner: isize, spots: Vec<WordSpot>) {
        disarm_follow();
        OWNER.store(owner, Ordering::SeqCst);
        let existing = lock_words().rows.clone();
        let mut kept = Vec::new();
        let mut made = Vec::new();
        for spot in spots {
            if let Some(chip) = existing.iter().find(|chip| chip.id == spot.id) {
                kept.push((chip.hwnd, spot));
            } else {
                made.push(spot);
            }
        }
        let kept_hwnds: Vec<isize> = kept.iter().map(|(hwnd, _)| *hwnd).collect();
        let gone: Vec<isize> = existing
            .iter()
            .filter(|chip| !kept_hwnds.contains(&chip.hwnd))
            .map(|chip| chip.hwnd)
            .collect();
        {
            let mut book = lock_words();
            book.rows.retain(|chip| kept_hwnds.contains(&chip.hwnd));
            for (hwnd, spot) in &kept {
                if let Some(row) = book.rows.iter_mut().find(|chip| chip.hwnd == *hwnd) {
                    row.pin_on = spot.pin_on;
                    row.target = spot.target;
                    row.x = spot.x;
                    row.y = spot.y;
                    row.shown = true;
                }
            }
        }
        for hwnd in gone {
            let _ = unsafe { DestroyWindow(handle(hwnd)) };
        }
        for (hwnd, spot) in &kept {
            write_word(*hwnd, &spot.word);
            move_word(*hwnd, spot.x, spot.y);
        }
        for spot in made {
            if let Some(hwnd) = open_word(owner, &spot) {
                lock_words().rows.push(WordChip {
                    hwnd,
                    id: spot.id,
                    pin_on: spot.pin_on,
                    target: spot.target,
                    x: spot.x,
                    y: spot.y,
                    shown: true,
                });
            }
        }
        arm_follow();
    }

    pub fn drop_words() {
        disarm_follow();
        OWNER.store(0, Ordering::SeqCst);
        let rows = std::mem::take(&mut lock_words().rows);
        for chip in rows {
            let _ = unsafe { DestroyWindow(handle(chip.hwnd)) };
        }
    }

    fn open_word(owner: isize, spot: &WordSpot) -> Option<isize> {
        let wide = utf16(&spot.word);
        let parent = (owner != 0).then(|| handle(owner));
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED,
                w!("BUTTON"),
                PCWSTR(wide.as_ptr()),
                WS_POPUP | WS_VISIBLE,
                spot.x,
                spot.y,
                WORD_W,
                WORD_H,
                parent,
                None,
                None,
                None,
            )
        }
        .ok()?;
        hook_word(hwnd);
        draw_badge(hwnd);
        move_word(hwnd.0 as isize, spot.x, spot.y);
        Some(hwnd.0 as isize)
    }

    fn hook_word(hwnd: HWND) {
        let prev = unsafe { SetWindowLongPtrW(hwnd, GWLP_WNDPROC, word_proc as *const () as isize) };
        let mut book = lock_words();
        if book.base == 0 && prev != 0 {
            book.base = prev;
        }
    }

    fn write_word(raw: isize, word: &str) {
        let wide = utf16(word);
        let hwnd = handle(raw);
        let _ = unsafe { SetWindowTextW(hwnd, PCWSTR(wide.as_ptr())) };
        draw_badge(hwnd);
    }

    fn window_box(raw: isize) -> Option<(i32, i32, i32, i32)> {
        if raw == 0 {
            return None;
        }
        let mut rect = RECT::default();
        unsafe { GetWindowRect(handle(raw), &mut rect) }.ok()?;
        Some((rect.left, rect.top, rect.right, rect.bottom))
    }

    fn arm_follow() {
        disarm_follow();
        let hwnd = lock_words().rows.first().map(|chip| chip.hwnd).unwrap_or(0);
        if hwnd == 0 {
            return;
        }
        let id = unsafe { SetTimer(Some(handle(hwnd)), FOLLOW_ID, FOLLOW_MS, Some(follow_tick)) };
        if id != 0 {
            FOLLOW_HWND.store(hwnd, Ordering::SeqCst);
        }
    }

    fn disarm_follow() {
        let hwnd = FOLLOW_HWND.swap(0, Ordering::SeqCst);
        if hwnd != 0 {
            let _ = unsafe { KillTimer(Some(handle(hwnd)), FOLLOW_ID) };
        }
    }

    unsafe extern "system" fn follow_tick(_hwnd: HWND, _msg: u32, _id: usize, _time: u32) {
        slide_words();
    }

    fn slide_words() {
        let avoid = window_box(OWNER.load(Ordering::SeqCst));
        let chips = lock_words().rows.clone();
        let layers = layers_for();
        let mut moved = Vec::new();
        for mut chip in chips {
            let alive = unsafe { IsWindow(Some(handle(chip.target))) }.as_bool();
            let corner = if alive {
                open_corner(chip.target, &layers, avoid)
            } else {
                None
            };
            match corner {
                Some((x, y)) => {
                    if !chip.shown || chip.x != x || chip.y != y {
                        move_word(chip.hwnd, x, y);
                        chip.x = x;
                        chip.y = y;
                        chip.shown = true;
                    }
                }
                None if chip.shown => {
                    let _ = unsafe { ShowWindow(handle(chip.hwnd), SW_HIDE) };
                    chip.shown = false;
                }
                None => {}
            }
            moved.push(chip);
        }
        let mut book = lock_words();
        for fresh in moved {
            if let Some(row) = book.rows.iter_mut().find(|row| row.hwnd == fresh.hwnd) {
                row.x = fresh.x;
                row.y = fresh.y;
                row.shown = fresh.shown;
            }
        }
    }

    pub fn set_skin(index: u8) {
        BADGE_SKIN.store(index, Ordering::SeqCst);
    }

    /// 스킨을 바꾸면 떠 있는 단추를 다시 그린다.
    pub fn redraw_words() {
        let rows = lock_words().rows.clone();
        for chip in rows {
            draw_badge(handle(chip.hwnd));
        }
    }

    /// 글자와 스킨으로 단추 그림을 만든다. 화면이나 창은 건드리지 않는다.
    pub fn badge_image(word: &str, skin: u8) -> Option<Vec<u32>> {
        use crate::pin_badge::{look, pixels, skin_name, text_span, BADGE_H, BADGE_W};
        use windows::Win32::Graphics::Gdi::{
            CreateCompatibleDC, CreateDIBSection, CreateFontW, DeleteDC, DeleteObject, GdiFlush, ANTIALIASED_QUALITY,
            BITMAPINFO, BITMAPINFOHEADER, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DIB_RGB_COLORS, FW_BOLD, HGDIOBJ,
            OUT_DEFAULT_PRECIS,
        };

        let pinned = word == "해제";
        let face = look(skin_name(skin), pinned);
        let mut wide: Vec<u16> = word.encode_utf16().collect();
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: BADGE_W as i32,
                biHeight: -(BADGE_H as i32),
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        unsafe {
            let dc = CreateCompatibleDC(None);
            if dc.is_invalid() {
                return None;
            }
            let mut bits: *mut c_void = std::ptr::null_mut();
            let Ok(bitmap) = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0) else {
                let _ = DeleteDC(dc);
                return None;
            };
            let mut image = None;
            if !bits.is_null() {
                let buffer = std::slice::from_raw_parts_mut(bits.cast::<u32>(), BADGE_W * BADGE_H);
                let old_bitmap = SelectObject(dc, HGDIOBJ(bitmap.0));
                // 검은 바탕에 흰 글자를 그려 덮임 값만 가져온다.
                buffer.fill(0);
                let font = CreateFontW(
                    -13,
                    0,
                    0,
                    0,
                    FW_BOLD.0 as i32,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET,
                    OUT_DEFAULT_PRECIS,
                    CLIP_DEFAULT_PRECIS,
                    ANTIALIASED_QUALITY,
                    0,
                    w!("Malgun Gothic"),
                );
                let old_font = SelectObject(dc, HGDIOBJ(font.0));
                let _ = SetBkMode(dc, TRANSPARENT);
                let _ = SetTextColor(dc, COLORREF(0x00FF_FFFF));
                let (left, right) = text_span(face.shape);
                let mut rect = RECT { left, top: 0, right, bottom: BADGE_H as i32 - 2 };
                let _ = DrawTextW(dc, &mut wide, &mut rect, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                let _ = GdiFlush();
                let text: Vec<u8> = buffer.iter().map(|value| ((value >> 8) & 0xff) as u8).collect();
                image = Some(pixels(&face, pinned, &text));
                SelectObject(dc, old_font);
                SelectObject(dc, old_bitmap);
                let _ = DeleteObject(HGDIOBJ(font.0));
            }
            let _ = DeleteObject(HGDIOBJ(bitmap.0));
            let _ = DeleteDC(dc);
            image
        }
    }

    /// 창 글자(`앞에`·`해제`)를 읽어 스킨 모양으로 올린다. 완전히 투명한 모서리는 눌리지 않는다.
    fn draw_badge(hwnd: HWND) {
        use crate::pin_badge::{BADGE_H, BADGE_W};
        use windows::Win32::Foundation::{POINT, SIZE};
        use windows::Win32::Graphics::Gdi::{
            CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO,
            BITMAPINFOHEADER, BLENDFUNCTION, DIB_RGB_COLORS, HGDIOBJ,
        };
        use windows::Win32::UI::WindowsAndMessaging::{UpdateLayeredWindow, ULW_ALPHA};

        let mut wide = [0_u16; 8];
        let len = unsafe { GetWindowTextW(hwnd, &mut wide) }.max(0) as usize;
        let word = String::from_utf16_lossy(&wide[..len.min(wide.len())]);
        let Some(image) = badge_image(&word, BADGE_SKIN.load(Ordering::SeqCst)) else {
            return;
        };
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: BADGE_W as i32,
                biHeight: -(BADGE_H as i32),
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        unsafe {
            let dc = CreateCompatibleDC(None);
            if dc.is_invalid() {
                return;
            }
            let mut bits: *mut c_void = std::ptr::null_mut();
            let Ok(bitmap) = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0) else {
                let _ = DeleteDC(dc);
                return;
            };
            if !bits.is_null() {
                std::slice::from_raw_parts_mut(bits.cast::<u32>(), BADGE_W * BADGE_H).copy_from_slice(&image);
                let old = SelectObject(dc, HGDIOBJ(bitmap.0));
                let size = SIZE { cx: BADGE_W as i32, cy: BADGE_H as i32 };
                let origin = POINT { x: 0, y: 0 };
                let mix = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    BlendFlags: 0,
                    SourceConstantAlpha: 255,
                    AlphaFormat: AC_SRC_ALPHA as u8,
                };
                let _ = UpdateLayeredWindow(
                    hwnd,
                    None,
                    None,
                    Some(&size),
                    Some(dc),
                    Some(&origin),
                    COLORREF(0),
                    Some(&mix),
                    ULW_ALPHA,
                );
                SelectObject(dc, old);
            }
            let _ = DeleteObject(HGDIOBJ(bitmap.0));
            let _ = DeleteDC(dc);
        }
    }

    /// 모양은 `draw_badge`가 올린다. 여기서는 그리기 요청만 마친다.
    fn paint_word(hwnd: HWND) {
        let mut paint = PAINTSTRUCT::default();
        let dc = unsafe { BeginPaint(hwnd, &mut paint) };
        if !dc.is_invalid() {
            let _ = unsafe { EndPaint(hwnd, &paint) };
        }
    }

    fn move_word(raw: isize, x: i32, y: i32) {
        let _ = unsafe {
            SetWindowPos(
                handle(raw),
                Some(HWND_TOPMOST),
                x,
                y,
                WORD_W,
                WORD_H,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )
        };
    }

    fn utf16(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    unsafe extern "system" fn word_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if msg == WM_ERASEBKGND {
            return LRESULT(1);
        }
        if msg == WM_PAINT {
            paint_word(hwnd);
            return LRESULT(0);
        }
        if msg == WM_MOUSEACTIVATE {
            return LRESULT(MA_NOACTIVATE as isize);
        }
        if msg == WM_LBUTTONUP {
            let job = click_job(hwnd.0 as isize);
            let drawn = call_word_base(hwnd, msg, wparam, lparam);
            if let Some((id, pin_on)) = job {
                press_word(id, pin_on);
            }
            return drawn;
        }
        call_word_base(hwnd, msg, wparam, lparam)
    }

    fn click_job(raw: isize) -> Option<(String, bool)> {
        lock_words()
            .rows
            .iter()
            .find(|chip| chip.hwnd == raw)
            .map(|chip| (chip.id.clone(), chip.pin_on))
    }

    fn press_word(id: String, pin_on: bool) {
        if BUSY.swap(true, Ordering::SeqCst) {
            return;
        }
        let note = if let Some(app) = HOST.get() {
            let book = app.state::<PinBook>();
            let result = apply_pin(&book, &id, pin_on);
            crate::hold_panel_above(app);
            sync_beside(app);
            match result {
                Ok(()) => String::new(),
                Err(text) => text,
            }
        } else {
            String::new()
        };
        if let Some(app) = HOST.get() {
            let _ = app.emit_to("main", "pin-words-changed", note);
        }
        BUSY.store(false, Ordering::SeqCst);
    }

    fn call_word_base(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        let base = lock_words().base;
        if base == 0 {
            return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
        }
        let prev = unsafe { std::mem::transmute::<isize, WNDPROC>(base) };
        unsafe { CallWindowProcW(prev, hwnd, msg, wparam, lparam) }
    }
}

#[cfg(not(windows))]
mod native {
    use super::*;

    const ONLY_HERE: &str = "이 PC에서만 바꿉니다.";

    impl PinBook {
        pub fn holding(&self) -> bool {
            false
        }
    }

    pub fn raise(_raw: isize) {}

    pub fn keep_plain_in_front(_raw: isize) {}

    pub fn release_all_on_exit(_book: &PinBook) {}

    pub fn sync_beside(_app: &AppHandle) {}

    pub fn apply_pin(_book: &PinBook, _id: &str, _pinned: bool) -> Result<(), String> {
        Err(ONLY_HERE.into())
    }

    pub fn reveal(_book: &PinBook, _id: &str) -> Result<(), String> {
        Err(ONLY_HERE.into())
    }

    pub fn place_area(_book: &PinBook, _id: &str, _kind: u8, _index: u8) -> Result<(), String> {
        Err(ONLY_HERE.into())
    }

    pub fn release_ours(_book: &PinBook) -> Result<(), String> {
        Err(ONLY_HERE.into())
    }

    pub fn board(_book: &PinBook) -> PinBoard {
        PinBoard { rows: Vec::new(), holding: false }
    }

    pub fn remember_host(_app: &AppHandle) {}

    pub fn bump_wave() -> u64 {
        0
    }

    pub fn wave_is(_token: u64) -> bool {
        true
    }

    pub fn panel_raw(_window: &WebviewWindow) -> isize {
        0
    }

    pub fn panel_box(_window: &WebviewWindow) -> Option<(i32, i32, i32, i32)> {
        None
    }

    pub fn word_spots(_book: &PinBook, _avoid: Option<(i32, i32, i32, i32)>) -> Vec<()> {
        Vec::new()
    }

    pub fn show_words(_owner: isize, _spots: Vec<()>) {}

    pub fn drop_words() {}
}

pub use native::{keep_plain_in_front, raise, release_all_on_exit};
#[cfg(all(test, windows))]
use native::{apply_pin, is_topmost, place_area, release_ours, reveal, set_topmost};

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use windows::core::w;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, IsIconic, ShowWindow, SW_SHOWMINNOACTIVE, WS_EX_TOOLWINDOW, WS_OVERLAPPED,
    };

    fn face() -> WindowFace {
        WindowFace {
            visible: true,
            own: false,
            tool: false,
            app: false,
            owned: false,
            cloaked: false,
            class: "Chrome_WidgetWin_1".into(),
            title: "원격연수 강의실".into(),
        }
    }

    fn seen(hwnd: isize, pid: u32, topmost: bool) -> Seen {
        Seen { hwnd, pid, topmost }
    }

    fn first_id(book: &PinBook, hwnd: isize, pid: u32) -> String {
        book.reconcile(&[seen(hwnd, pid, false)], |_, _| Some(false))[0].0.clone()
    }

    #[test]
    #[ignore = "눈으로 확인할 때만 그림을 만든다"]
    fn write_badge_sheet() {
        use crate::pin_badge::{skin_index, BADGE_H, BADGE_W};
        let Ok(path) = std::env::var("PIN_BADGE_SHEET") else {
            return;
        };
        let names = ["teal", "teal-dark", "paper", "bright", "dusk", "folder-tab", "grid-note", "timetable", "window", "chalk"];
        let (cell_w, cell_h) = (BADGE_W + 16, BADGE_H + 12);
        let (width, height) = (cell_w * 2, cell_h * names.len());
        let mut sheet = vec![0x00FF_FFFF_u32; width * height];
        for (row, name) in names.iter().enumerate() {
            for (column, word) in ["앞에", "해제"].iter().enumerate() {
                let image = super::native::badge_image(word, skin_index(name)).expect("그림");
                for y in 0..BADGE_H {
                    for x in 0..BADGE_W {
                        let value = image[y * BADGE_W + x];
                        let rest = 255 - (value >> 24);
                        let part = |shift: u32| (((value >> shift) & 0xff) + rest).min(255) << shift;
                        sheet[(row * cell_h + 6 + y) * width + column * cell_w + 8 + x] = part(16) | part(8) | part(0);
                    }
                }
            }
        }
        let size = width * height * 4;
        let mut file = Vec::with_capacity(54 + size);
        file.extend_from_slice(b"BM");
        for value in [54 + size as u32, 0, 54, 40, width as u32, (-(height as i32)) as u32] {
            file.extend_from_slice(&value.to_le_bytes());
        }
        file.extend_from_slice(&1_u16.to_le_bytes());
        file.extend_from_slice(&32_u16.to_le_bytes());
        for value in [0, size as u32, 2835, 2835, 0, 0] {
            file.extend_from_slice(&u32::to_le_bytes(value));
        }
        for value in sheet {
            file.extend_from_slice(&value.to_le_bytes());
        }
        std::fs::write(path, file).expect("그림 저장");
    }

    #[test]
    fn listable_rules() {
        assert!(listable(&face()));
        assert!(!listable(&WindowFace { visible: false, ..face() }));
        assert!(!listable(&WindowFace { own: true, ..face() }));
        assert!(!listable(&WindowFace { cloaked: true, ..face() }));
        assert!(!listable(&WindowFace { title: "  ".into(), ..face() }));
        assert!(!listable(&WindowFace { tool: true, ..face() }));
        assert!(!listable(&WindowFace { owned: true, ..face() }));
        assert!(listable(&WindowFace { owned: true, app: true, ..face() }));
        assert!(listable(&WindowFace { tool: true, app: true, ..face() }));
        for class in ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd"] {
            assert!(!listable(&WindowFace { class: class.into(), ..face() }), "{class}");
        }
    }

    #[test]
    fn title_is_clipped() {
        assert_eq!(clip_title("  강의\r\n창\t "), "강의 창");
        assert_eq!(clip_title(&"가".repeat(200)).chars().count(), 120);
    }

    #[test]
    fn word_names_match_the_list() {
        assert_eq!(word_for(PinState::Free), "앞에");
        assert_eq!(word_for(PinState::Ours), "해제");
        assert_eq!(word_for(PinState::Other), "해제");
    }

    #[test]
    fn word_stays_inside_and_off_the_panel() {
        assert_eq!(word_corner(100, 100, 500, 400, None), Some((420, 132)));
        assert_eq!(word_corner(100, 100, 500, 400, Some((400, 100, 520, 200))), Some((108, 132)));
        assert_eq!(word_corner(0, 0, 200, 200, Some((-10, -10, 400, 400))), None);
        assert_eq!(word_corner(0, 0, 40, 20, None), None);
    }

    #[test]
    fn covered_word_moves_or_hides() {
        let front = Spot { left: 400, top: 100, right: 510, bottom: 180 };
        assert_eq!(word_corner_clear(100, 100, 500, 400, None, &[front]), Some((108, 132)));
        let wall = Spot { left: 0, top: 0, right: 800, bottom: 800 };
        assert_eq!(word_corner_clear(100, 100, 500, 400, None, &[wall]), None);
        assert_eq!(word_corner_clear(100, 100, 500, 400, None, &[]), Some((420, 132)));
    }

    #[test]
    fn area_cells_cover_the_square_once() {
        for kind in 0..8 {
            let mut mark = [[0_u8; 12]; 12];
            let cells = area_cells(kind);
            assert!(!cells.is_empty(), "{kind}");
            for cell in cells {
                assert_eq!(cell.parts, 12);
                for y in cell.top..cell.bottom {
                    for x in cell.left..cell.right {
                        mark[usize::from(y)][usize::from(x)] += 1;
                    }
                }
            }
            assert!(mark.iter().flatten().all(|count| *count == 1), "{kind}");
        }
        assert!(area_cells(8).is_empty());
    }

    #[test]
    fn area_spot_keeps_the_outer_edge() {
        let work = Spot { left: 0, top: 0, right: 1001, bottom: 501 };
        let cells = area_cells(0);
        let first = area_spot(work, cells[0]).expect("왼쪽 위");
        let second = area_spot(work, cells[1]).expect("오른쪽 위");
        assert_eq!(first.right, second.left);
        assert_eq!(second.right, 1001);
        let lower = area_spot(work, cells[3]).expect("오른쪽 아래");
        assert_eq!(lower.right, 1001);
        assert_eq!(lower.bottom, 501);
    }

    #[test]
    fn shift_keeps_the_size() {
        let work = Spot { left: 0, top: 0, right: 1000, bottom: 800 };
        let off = Spot { left: -40, top: 10, right: 360, bottom: 410 };
        assert_eq!(
            shift_inside(work, off),
            Spot { left: 0, top: 10, right: 400, bottom: 410 }
        );
        let wide = Spot { left: 900, top: 10, right: 1400, bottom: 410 };
        let pulled = shift_inside(work, wide);
        assert_eq!(pulled.right - pulled.left, 500);
        assert_eq!(pulled.right, 1000);
        let huge = Spot { left: -10, top: -10, right: 2000, bottom: 2000 };
        let parked = shift_inside(work, huge);
        assert_eq!(parked.left, 0);
        assert_eq!(parked.top, 0);
        assert_eq!(parked.right - parked.left, 2010);
    }

    #[test]
    fn follow_interval_is_one_frame() {
        assert_eq!(FOLLOW_MS, 16);
    }

    #[test]
    fn word_fill_matches_the_word() {
        assert_eq!((super::WORD_W, super::WORD_H), (72, 28));
        // 글자가 그림에 실제로 올라간다.
        let skin = crate::pin_badge::skin_index("teal");
        let free = super::native::badge_image("앞에", skin).expect("그림");
        let other = super::native::badge_image("    ", skin).expect("그림");
        assert_ne!(free, other);
    }

    #[test]
    fn ids_survive_and_pid_reuse_gets_new_id() {
        let book = PinBook::new();
        let first = first_id(&book, 10, 1);
        assert_eq!(first_id(&book, 10, 1), first);
        let reused = first_id(&book, 10, 2);
        assert_ne!(reused, first);
        assert_eq!(book.target(&first), None);
        assert_eq!(book.target(&reused), Some((10, 2)));
    }

    #[test]
    fn hidden_pinned_window_stays_in_book() {
        let book = PinBook::new();
        let id = first_id(&book, 10, 1);
        book.mark(&id, true);
        assert!(book.reconcile(&[], |_, _| Some(true)).is_empty());
        assert_eq!(book.ours(), vec![(10, 1)]);
        assert_eq!(book.target(&id), Some((10, 1)));
        let back = book.reconcile(&[seen(10, 1, true)], |_, _| Some(true));
        assert_eq!(back, vec![(id, PinState::Ours)]);
    }

    #[test]
    fn outside_release_drops_ownership() {
        let book = PinBook::new();
        let id = first_id(&book, 10, 1);
        book.mark(&id, true);
        let freed = book.reconcile(&[seen(10, 1, false)], |_, _| Some(false));
        assert_eq!(freed, vec![(id.clone(), PinState::Free)]);
        assert!(book.ours().is_empty());
        let outside = book.reconcile(&[seen(10, 1, true)], |_, _| Some(true));
        assert_eq!(outside, vec![(id, PinState::Other)]);
    }

    #[test]
    fn closed_pinned_window_stops_holding() {
        let book = PinBook::new();
        let id = first_id(&book, 10, 1);
        assert!(!book.holding_with(|_, _| Some(true)));
        book.mark(&id, true);
        assert!(book.holding_with(|_, _| Some(true)));
        assert!(!book.holding_with(|_, _| Some(false)));
        assert!(!book.holding_with(|_, _| None));
        book.reconcile(&[], |_, _| None);
        assert!(book.ours().is_empty());
    }

    /// 이 시험 소유의 보조 창으로 실제 Windows 호출을 확인한다.
    #[test]
    fn real_window_pins_and_releases() {
        let hwnd = tool_window();
        let raw = hwnd.0 as isize;
        assert!(set_topmost(raw, true, true));
        assert!(is_topmost(raw));
        assert!(set_topmost(raw, false, true));
        assert!(!is_topmost(raw));

        let book = PinBook::new();
        let id = first_id(&book, raw, std::process::id());
        assert!(set_topmost(raw, true, true));
        book.mark(&id, true);
        assert!(book.holding());
        release_all_on_exit(&book);
        assert!(!is_topmost(raw));
        assert!(!book.holding());

        unsafe { DestroyWindow(hwnd) }.expect("시험 창 닫기");
        assert!(!set_topmost(raw, true, true));
    }

    fn tool_window() -> HWND {
        unsafe {
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!("pin-test"),
                WS_OVERLAPPED,
                0,
                0,
                10,
                10,
                None,
                None,
                None,
                None,
            )
        }
        .expect("시험 창")
    }

    #[test]
    fn pin_and_release_by_id() {
        let hwnd = tool_window();
        let raw = hwnd.0 as isize;
        let book = PinBook::new();
        assert_eq!(apply_pin(&book, "w999", true), Err(CLOSED.to_string()));
        let id = first_id(&book, raw, std::process::id());

        let _ = unsafe { ShowWindow(hwnd, SW_SHOWMINNOACTIVE) };
        assert!(unsafe { IsIconic(hwnd) }.as_bool());
        assert_eq!(apply_pin(&book, &id, true), Ok(()));
        // 돌아오기 전에 복원이 끝나 있어야, 뒤이어 올리는 패널이 그 창에 덮이지 않는다.
        assert!(!unsafe { IsIconic(hwnd) }.as_bool());
        assert!(is_topmost(raw));
        assert_eq!(book.ours(), vec![(raw, std::process::id())]);

        assert_eq!(release_ours(&book), Ok(()));
        assert!(!is_topmost(raw));
        assert!(book.ours().is_empty());

        unsafe { DestroyWindow(hwnd) }.expect("시험 창 닫기");
        assert_eq!(apply_pin(&book, &id, true), Err(CLOSED.to_string()));
    }

    #[test]
    fn reveal_restores_without_keeping_topmost() {
        let book = PinBook::new();
        assert_eq!(reveal(&book, "w999"), Err(CLOSED.to_string()));
        let hwnd = tool_window();
        let raw = hwnd.0 as isize;
        let id = first_id(&book, raw, std::process::id());
        let _ = unsafe { ShowWindow(hwnd, SW_SHOWMINNOACTIVE) };
        assert!(unsafe { IsIconic(hwnd) }.as_bool());
        assert_eq!(reveal(&book, &id), Ok(()));
        assert!(!unsafe { IsIconic(hwnd) }.as_bool());
        assert!(!is_topmost(raw));
        unsafe { DestroyWindow(hwnd) }.expect("시험 창 닫기");
    }

    #[test]
    fn place_area_fills_only_a_pinned_window() {
        let book = PinBook::new();
        let hwnd = tool_window();
        let id = first_id(&book, hwnd.0 as isize, std::process::id());
        assert_eq!(place_area(&book, &id, 0, 0), Err(NOT_OURS.to_string()));
        book.mark(&id, true);
        assert_eq!(place_area(&book, &id, 0, 9), Err(BAD_CELL.to_string()));
        assert_eq!(place_area(&book, &id, 0, 0), Ok(()));
        unsafe { DestroyWindow(hwnd) }.expect("시험 창 닫기");
    }

    #[test]
    fn place_area_keeps_topmost() {
        let book = PinBook::new();
        let hwnd = tool_window();
        let raw = hwnd.0 as isize;
        let id = first_id(&book, raw, std::process::id());
        book.mark(&id, true);
        assert!(set_topmost(raw, true, true));
        assert_eq!(place_area(&book, &id, 0, 0), Ok(()));
        assert!(is_topmost(raw));
        assert!(book.ours_id(&id));
        unsafe { DestroyWindow(hwnd) }.expect("시험 창 닫기");
    }

    #[test]
    fn taken_cell_stays_until_release() {
        let book = PinBook::new();
        let first = tool_window();
        let second = tool_window();
        let rows = book.reconcile(
            &[
                seen(first.0 as isize, std::process::id(), true),
                seen(second.0 as isize, std::process::id(), true),
            ],
            |_, _| Some(true),
        );
        let left = rows[0].0.clone();
        let right = rows[1].0.clone();
        book.mark(&left, true);
        book.mark(&right, true);
        assert_eq!(place_area(&book, &left, 0, 0), Ok(()));
        assert_eq!(place_area(&book, &right, 0, 0), Err(CELL_TAKEN.to_string()));
        assert_eq!(place_area(&book, &left, 0, 1), Ok(()));
        assert_eq!(place_area(&book, &right, 0, 0), Ok(()));
        book.mark(&left, false);
        assert_eq!(place_area(&book, &right, 0, 1), Ok(()));
        unsafe {
            DestroyWindow(first).expect("시험 창 닫기");
            DestroyWindow(second).expect("시험 창 닫기");
        }
    }

    #[test]
    fn reveal_keeps_a_pinned_window() {
        let book = PinBook::new();
        let hwnd = tool_window();
        let raw = hwnd.0 as isize;
        let id = first_id(&book, raw, std::process::id());
        book.mark(&id, true);
        assert!(set_topmost(raw, true, true));
        assert_eq!(reveal(&book, &id), Ok(()));
        assert!(is_topmost(raw));
        assert!(book.ours_id(&id));
        unsafe { DestroyWindow(hwnd) }.expect("시험 창 닫기");
    }

    #[test]
    fn outside_pin_is_not_taken_over() {
        let hwnd = tool_window();
        let raw = hwnd.0 as isize;
        let book = PinBook::new();
        let id = first_id(&book, raw, std::process::id());
        assert!(set_topmost(raw, true, true));

        assert_eq!(apply_pin(&book, &id, true), Ok(()));
        assert!(book.ours().is_empty());
        assert_eq!(release_ours(&book), Ok(()));
        assert!(is_topmost(raw));

        assert_eq!(apply_pin(&book, &id, false), Ok(()));
        assert!(!is_topmost(raw));
        unsafe { DestroyWindow(hwnd) }.expect("시험 창 닫기");
    }
}

#[cfg(test)]
mod beside_tests {
    use super::{beside_spot, Spot};

    fn spot(left: i32, top: i32, right: i32, bottom: i32) -> Spot {
        Spot { left, top, right, bottom }
    }

    fn work() -> Spot {
        spot(0, 0, 1920, 1080)
    }

    #[test]
    fn clear_window_stays() {
        let pin = spot(0, 0, 800, 1080);
        let born = spot(1000, 200, 1600, 800);
        assert_eq!(beside_spot(work(), &[pin], born), None);
    }

    #[test]
    fn covered_window_moves_to_the_open_side() {
        let pin = spot(0, 0, 800, 1080);
        let born = spot(100, 100, 900, 800);
        let next = beside_spot(work(), &[pin], born).expect("옆 칸");
        assert!(!next.hits(pin));
        assert!(next.left >= pin.right);
        assert_eq!(next.width(), born.width());
        assert_eq!(next.height(), born.height());
    }

    #[test]
    fn full_pin_has_no_side_room() {
        let pin = work();
        let born = spot(200, 200, 900, 800);
        assert_eq!(beside_spot(work(), &[pin], born), None);
    }

    #[test]
    fn narrow_strip_is_left_alone() {
        let pin = spot(0, 0, 1700, 1080);
        let born = spot(400, 200, 1200, 800);
        assert_eq!(beside_spot(work(), &[pin], born), None);
    }

    #[test]
    fn wide_window_shrinks_into_the_open_side() {
        let pin = spot(0, 0, 1400, 1080);
        let born = spot(200, 100, 1500, 900);
        let next = beside_spot(work(), &[pin], born).expect("줄어든 칸");
        assert!(!next.hits(pin));
        assert!(next.width() < born.width());
        assert!(next.width() >= 320);
        assert!(next.right <= 1920);
    }

    #[test]
    fn gap_between_two_pins_is_used() {
        let left = spot(0, 80, 500, 1000);
        let right = spot(1400, 80, 1900, 1000);
        let born = spot(100, 200, 700, 800);
        let next = beside_spot(work(), &[left, right], born).expect("사이 칸");
        assert!(!next.hits(left));
        assert!(!next.hits(right));
        assert!(next.left >= left.right);
        assert!(next.right <= right.left);
    }
}
