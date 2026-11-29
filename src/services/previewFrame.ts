import { invoke } from "@tauri-apps/api/core";
import { currentMonitor, getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";

/** 미리보기 모서리. 아래 경계는 edge. */
export type PreviewCorner = "nw" | "ne" | "sw" | "se";

const REST_MAX_W = 720;
const REST_MAX_H = 900;

type Origin = { width: number; height: number; padX: number; top: number };

let held = false;
let origin: Origin | null = null;
let generation = 0;
let clearTimer = 0;
let tail: Promise<void> = Promise.resolve();

function enqueue(task: () => Promise<void>): void {
  tail = tail.then(task, task);
}

function clampZoom(value: number): number {
  if (!Number.isFinite(value)) {
    return 1;
  }
  return Math.min(8, Math.max(0.25, value));
}

/** 창 크기를 이 미리보기가 잠깐 바꾼 동안이면 참. 저장 루프가 그 크기를 남기지 않게 한다. */
export function previewFrameHeld(): boolean {
  return held;
}

async function markHold(next: boolean): Promise<void> {
  held = next;
  try {
    await invoke("hold_preview_frame", { hold: next });
  } catch {
    // 브라우저 미리보기에는 창 명령이 없다.
  }
}

function scheduleHoldClear(): void {
  const token = ++generation;
  window.clearTimeout(clearTimer);
  clearTimer = window.setTimeout(() => {
    if (token !== generation) {
      return;
    }
    void markHold(false);
  }, 500);
}

/** 모서리를 누르는 순간 창 크기를 기억한다. */
export function armPreviewFrame(frame: HTMLElement): void {
  enqueue(async () => {
    if (origin) {
      return;
    }
    try {
      const panel = getCurrentWindow();
      if (panel.label !== "main") {
        return;
      }
      const scale = await panel.scaleFactor();
      const inner = await panel.innerSize();
      const width = inner.width / scale;
      const height = inner.height / scale;
      const lane = frame.clientWidth;
      origin = {
        width,
        height,
        padX: Math.max(0, width - lane),
        top: Math.max(0, frame.getBoundingClientRect().top),
      };
    } catch {
      // 브라우저 미리보기
    }
  });
}

async function restoreOriginSize(): Promise<void> {
  const back = origin;
  if (!back) {
    return;
  }
  try {
    const panel = getCurrentWindow();
    await panel.setMaxSize(new LogicalSize(REST_MAX_W, REST_MAX_H));
    await panel.setSize(new LogicalSize(Math.round(back.width), Math.round(back.height)));
  } catch {
    // 브라우저 미리보기
  }
  scheduleHoldClear();
}

/** 사진이 칸보다 넓으면 창을 화면 작업 영역 안에서 키운다. 다시 들어가면 원래 창으로 되돌린다. */
export function growLauncherForPhoto(photoWidth: number, photoHeight: number, lane: number): void {
  enqueue(async () => {
    if (!origin) {
      return;
    }
    if (photoWidth <= lane + 1) {
      if (held) {
        await restoreOriginSize();
      }
      return;
    }
    try {
      const panel = getCurrentWindow();
      if (panel.label !== "main") {
        return;
      }
      const scale = await panel.scaleFactor();
      const inner = await panel.innerSize();
      const outer = await panel.outerSize();
      const chromeW = Math.max(0, (outer.width - inner.width) / scale);
      const chromeH = Math.max(0, (outer.height - inner.height) / scale);
      const monitor = await currentMonitor();
      const workW = monitor ? monitor.workArea.size.width / scale - chromeW - 8 : origin.width;
      const workH = monitor ? monitor.workArea.size.height / scale - chromeH - 8 : origin.height;
      const capW = Math.max(origin.width, workW);
      const capH = Math.max(origin.height, workH);
      const desiredW = Math.min(capW, Math.max(origin.width, photoWidth + origin.padX));
      const desiredH = Math.min(capH, Math.max(origin.height, origin.top + photoHeight + 20));
      generation += 1;
      window.clearTimeout(clearTimer);
      await markHold(true);
      await panel.setMaxSize(new LogicalSize(Math.ceil(capW), Math.ceil(capH)));
      await panel.setSize(new LogicalSize(Math.round(desiredW), Math.round(desiredH)));
    } catch {
      // 브라우저 미리보기
    }
  });
}

/** 사진 화면을 떠날 때 창을 되돌리고 기억한 크기를 잊는다. */
export function endPreviewFrame(): void {
  enqueue(async () => {
    const back = origin;
    origin = null;
    if (!back) {
      scheduleHoldClear();
      return;
    }
    try {
      const panel = getCurrentWindow();
      await panel.setMaxSize(new LogicalSize(REST_MAX_W, REST_MAX_H));
      await panel.setSize(new LogicalSize(Math.round(back.width), Math.round(back.height)));
    } catch {
      // 브라우저 미리보기
    }
    scheduleHoldClear();
  });
}

export function edgeZoom(startZoom: number, startHeight: number, originY: number, clientY: number): number {
  const height = Math.max(1, startHeight);
  return clampZoom((startZoom * (height + (clientY - originY))) / height);
}

export function cornerZoom(
  startZoom: number,
  startWidth: number,
  startHeight: number,
  corner: PreviewCorner,
  originX: number,
  originY: number,
  clientX: number,
  clientY: number,
): number {
  const width = Math.max(1, startWidth);
  const height = Math.max(1, startHeight);
  const dx = clientX - originX;
  const dy = clientY - originY;
  const outX = corner === "nw" || corner === "sw" ? -dx : dx;
  const outY = corner === "nw" || corner === "ne" ? -dy : dy;
  const sx = (width + outX) / width;
  const sy = (height + outY) / height;
  return clampZoom(startZoom * Math.max(sx, sy));
}
