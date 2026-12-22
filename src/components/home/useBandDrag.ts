import { useEffect, useRef, type KeyboardEvent, type PointerEvent as ReactPointerEvent } from "react";
import { create } from "zustand";
import { floatBlockIfOutside } from "../../services/bandNoteService";
import { closeDragTip, moveDragTip, openDragTip } from "../../services/dragTipService";
import { useSettingsStore } from "../../stores/settingsStore";
import {
  asHomeBands,
  asHomeBandsHidden,
  asHomeBlocksHidden,
  HOME_BANDS,
  moveVisibleBand,
  placeHomeBand,
  type HomeBandId,
  type HomeBlockId,
} from "../../types/settings";

export interface BlockDrag {
  id: HomeBlockId;
  outside: boolean;
  overBin: boolean;
  /** 감추기 단추를 둘 곳: 잡은 높이와 반대편. */
  y: number;
  left: boolean;
  /** 잡은 칸의 색. 색이 없는 스킨은 비어 있다. */
  tone: string;
}

/** 감추기 단추가 차지하는 너비. 이 안에서 잡으면 단추를 왼쪽에 둔다. */
const BIN_REACH = 170;

/** 잡은 칸의 영역 색을 읽는다. */
function toneOf(grabbed: HTMLElement): string {
  const colored =
    grabbed.closest(".skin-zone, .skin-group") ?? grabbed.querySelector(".skin-zone, .skin-group") ?? grabbed;
  return getComputedStyle(colored).getPropertyValue("--c").trim();
}

/** 지금 끌고 있는 칸. 칸은 패널 여러 곳에 있어 한곳에 모아 둔다. */
export const useBlockDrag = create<{ drag: BlockDrag | null }>(() => ({ drag: null }));

const isBand = (id: HomeBlockId): id is HomeBandId => (HOME_BANDS as string[]).includes(id);

function orderNow(): HomeBandId[] {
  return asHomeBands(useSettingsStore.getState().settings.homeBands);
}

export function hideBlock(id: HomeBlockId): void {
  const { settings, update } = useSettingsStore.getState();
  if (id === "memo") {
    void update({ memoHomeHidden: true });
  } else if (isBand(id)) {
    void update({ homeBandsHidden: asHomeBandsHidden([...settings.homeBandsHidden, id]) });
  } else {
    void update({ homeBlocksHidden: asHomeBlocksHidden([...settings.homeBlocksHidden, id]) });
  }
}

/** 끌기를 시작하지 않는 자리. 바로가기 아이콘 줄은 단추뿐이라 단추에서도 끈다. */
const BUSY = "button, a, input, textarea, select, label, li";

/** 칸을 끌어 순서를 바꾸고(영역만), 감추기 칸에 놓거나 패널 밖에 놓는다. */
export function useBandDrag() {
  const stop = useRef<(() => void) | null>(null);

  useEffect(() => () => stop.current?.(), []);

  const begin = (event: ReactPointerEvent<HTMLElement>, id: HomeBlockId) => {
    const target = event.target as HTMLElement;
    if (event.button !== 0 || target.closest(id === "icons" ? "input, ul" : BUSY)) {
      return;
    }
    if (id !== "icons") {
      event.preventDefault();
    }
    stop.current?.();
    const startX = event.clientX;
    const startY = event.clientY;
    const tone = toneOf(event.currentTarget);
    // 오른쪽 끝에서 잡으면 단추가 마우스 밑에 생겨 그대로 감춰질 수 있다.
    const left = startX > window.innerWidth - BIN_REACH;
    const scroller = document.querySelector<HTMLElement>("[data-band-scroll]");
    // 순서가 바뀌면 제목 줄이 다시 그려지므로, 그대로 남는 뿌리 요소가 포인터를 잡는다.
    const holder = document.documentElement;
    const pointer = event.pointerId;
    let started = false;
    let overBin = false;
    let outside = false;
    let tipShown = false;

    const move = (next: PointerEvent) => {
      if (!started && Math.hypot(next.clientX - startX, next.clientY - startY) < 6) {
        return;
      }
      if (!started) {
        started = true;
        // 누르기만 한 것은 단추가 그대로 받도록, 끌기 시작한 뒤에 잡는다.
        holder.setPointerCapture(pointer);
        openDragTip();
      }
      outside =
        next.clientX < 0 || next.clientY < 0 || next.clientX >= window.innerWidth || next.clientY >= window.innerHeight;
      const under = outside ? null : document.elementFromPoint(next.clientX, next.clientY);
      overBin = Boolean(under?.closest("[data-band-bin]"));
      useBlockDrag.setState({ drag: { id, outside, overBin, y: startY, left, tone } });
      // 패널 밖에서는 안내 창이 커서를 따라가고, 안으로 돌아오면 숨는다.
      if (outside || tipShown) {
        moveDragTip(outside);
        tipShown = outside;
      }
      if (!under || overBin || !isBand(id)) {
        return;
      }
      if (scroller) {
        const box = scroller.getBoundingClientRect();
        if (next.clientY < box.top + 36) {
          scroller.scrollTop -= 12;
        } else if (next.clientY > box.bottom - 36) {
          scroller.scrollTop += 12;
        }
      }
      const block = under.closest<HTMLElement>("[data-band]");
      const other = block?.dataset.band as HomeBandId | undefined;
      if (!block || !other || other === id) {
        return;
      }
      // 대상의 가운데를 넘었을 때만 바꿔 위아래로 떨리지 않게 한다.
      const order = orderNow();
      const box = block.getBoundingClientRect();
      const down = order.indexOf(other) > order.indexOf(id);
      const middle = box.top + Math.min(box.height, 80) / 2;
      if (down ? next.clientY > middle : next.clientY < middle) {
        void useSettingsStore.getState().update({ homeBands: placeHomeBand(order, id, other) });
      }
    };
    const cleanup = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      window.removeEventListener("pointercancel", cancel);
      window.removeEventListener("keydown", escape, true);
      if (holder.hasPointerCapture(pointer)) {
        holder.releasePointerCapture(pointer);
      }
      stop.current = null;
      if (started) {
        closeDragTip();
      }
      useBlockDrag.setState({ drag: null });
    };
    const up = () => {
      cleanup();
      if (!started) {
        return;
      }
      // 끌고 난 자리의 단추가 눌린 것으로 되지 않게 한다.
      const swallow = (click: MouseEvent) => {
        click.stopPropagation();
        click.preventDefault();
      };
      window.addEventListener("click", swallow, true);
      window.setTimeout(() => window.removeEventListener("click", swallow, true), 0);
      if (overBin) {
        hideBlock(id);
      } else if (outside) {
        void floatBlockIfOutside(id);
      }
    };
    const cancel = () => cleanup();
    const escape = (key: globalThis.KeyboardEvent) => {
      if (key.key === "Escape") {
        key.preventDefault();
        key.stopPropagation();
        cleanup();
      }
    };

    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("pointercancel", cancel);
    window.addEventListener("keydown", escape, true);
    stop.current = cleanup;
  };

  /** 마우스를 쓰지 않을 때: 제목에서 Alt+위·아래로 옮기고 Delete로 감춘다. */
  const onKey = (event: KeyboardEvent<HTMLElement>, id: HomeBlockId) => {
    if (event.target !== event.currentTarget) {
      return;
    }
    if (isBand(id) && event.altKey && (event.key === "ArrowUp" || event.key === "ArrowDown")) {
      event.preventDefault();
      const hidden = asHomeBandsHidden(useSettingsStore.getState().settings.homeBandsHidden);
      const step = event.key === "ArrowUp" ? -1 : 1;
      void useSettingsStore.getState().update({ homeBands: moveVisibleBand(orderNow(), hidden, id, step) });
    } else if (event.key === "Delete") {
      event.preventDefault();
      hideBlock(id);
    }
  };

  const handle = (id: HomeBlockId) => ({
    "data-band-handle": true,
    tabIndex: 0,
    title: isBand(id) ? "끌어서 순서 바꾸기 · 밖에 놓으면 띄우기" : "끌어서 감추기 칸이나 패널 밖에 놓기",
    onPointerDown: (event: ReactPointerEvent<HTMLElement>) => begin(event, id),
    onKeyDown: (event: KeyboardEvent<HTMLElement>) => onKey(event, id),
  });

  return { handle };
}
