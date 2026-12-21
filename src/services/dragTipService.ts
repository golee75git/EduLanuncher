import { invoke } from "@tauri-apps/api/core";

/**
 * 칸을 끌어 패널 밖으로 나갈 때 커서 곁에 따라다니는 안내 창.
 * 창은 끌기를 시작할 때 만들고 끝나면 없앤다. 자리는 Rust가 운영체제의 커서 위치로 정한다.
 */
let opening: Promise<unknown> = Promise.resolve();

export function openDragTip(): void {
  opening = invoke("band_tip_open").catch(() => undefined);
}

export function moveDragTip(show: boolean): void {
  void invoke("band_tip_move", { show }).catch(() => undefined);
}

export function closeDragTip(): void {
  // 만드는 중에 닫기가 먼저 닿으면 창이 남으므로, 만들기가 끝난 뒤에 닫는다.
  const done = opening;
  opening = Promise.resolve();
  void done.then(() => invoke("band_tip_close").catch(() => undefined));
}
