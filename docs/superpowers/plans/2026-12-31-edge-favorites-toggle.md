# Edge 즐겨찾기 모음 표시·숨기기

**Goal:** 단축키 목록에서 누르면 열려 있는 Edge의 즐겨찾기 모음을 켜거나 끈다.

**Spec (승인된 미리보기):** `docs/favorites-bar-preview.html`

## Approaches

- **Edge 창에 Ctrl+Shift+B 보내기 (선택):** Edge 설정 파일·정책을 건드리지 않는다. Edge가 켜져 있어야 한다.
- Edge 정책 레지스트리 `FavoritesBarEnabled`: 브라우저가 "관리됨"이 되고 사용자가 직접 바꾸지 못해 제외.

## Constraints

- 새 crate 없음. 기존 `windows` 0.61에 `Win32_UI_Input_KeyboardAndMouse` feature만 추가.
- Edge 창이 맨 앞에 온 것을 확인한 뒤에만 키를 보낸다. 아니면 보내지 않고 알린다.
- 화면은 기존 단축키 줄 클래스를 그대로 써 스킨을 따른다.

## Tasks

1. `src-tauri/src/edge_favorites.rs`: `is_edge_window(class, exe_path, title, owned_or_tool) -> bool` (테스트 먼저), `toggle() -> Result<(), String>`. `lib.rs` `run_shortcut_action`에 `"edge-favbar"` 추가.
2. `shortcuts.ts`에 항목 추가(`done` 문구), `ShortcutPage`/`HomePage`에서 문자열 오류 표시, 안내 문구(`ShortcutPage`, `guideSteps`, `SettingsPage`) 갱신, `docs/IP_DESIGN_LOG.md` 기록.
3. 검증: `cargo test edge_favorites`, `npm run build`, 실제 Edge에서 누르기.
