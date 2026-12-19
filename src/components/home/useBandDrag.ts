import { useEffect, useRef, useState, type KeyboardEvent, type PointerEvent as ReactPointerEvent } from "react";
import { floatBandIfOutside } from "../../services/bandNoteService";
import { useSettingsStore } from "../../stores/settingsStore";
import {
  asHomeBands,
  asHomeBandsHidden,
  moveVisibleBand,
  placeHomeBand,
  type HomeBandId,
} from "../../types/settings";

export interface BandDragState {
  id: HomeBandId;
  outside: boolean;
  overBin: boolean;
}

function orderNow(): HomeBandId[] {
  return asHomeBands(useSettingsStore.getState().settings.homeBands);
}

function hideBand(id: HomeBandId): void {
  const hidden = asHomeBandsHidden(useSettingsStore.getState().settings.homeBandsHidden);
  void useSettingsStore.getState().update({ homeBandsHidden: asHomeBandsHidden([...hidden, id]) });
}

/** 영역 제목 줄을 끌어 순서를 바꾸고, 감추기 칸에 놓거나 패널 밖에 놓는다. */
export function useBandDrag() {
  const [drag, setDrag] = useState<BandDragState | null>(null);
  const stop = useRef<(() => void) | null>(null);

  useEffect(() => () => stop.current?.(), []);

  const begin = (event: ReactPointerEvent<HTMLElement>, id: HomeBandId) => {
    const target = event.target as HTMLElement;
    if (event.button !== 0 || target.closest("button, a, input")) {
      return;
    }
    event.preventDefault();
    stop.current?.();
    const startX = event.clientX;
    const startY = event.clientY;
    const scroller = event.currentTarget.closest<HTMLElement>("[data-band-scroll]");
    // 순서가 바뀌면 제목 줄이 다시 그려지므로, 그대로 남는 뿌리 요소가 포인터를 잡는다.
    const holder = document.documentElement;
    const pointer = event.pointerId;
    let started = false;
    let overBin = false;
    let outside = false;

    const move = (next: PointerEvent) => {
      if (!started && Math.hypot(next.clientX - startX, next.clientY - startY) < 6) {
        return;
      }
      started = true;
      outside =
        next.clientX < 0 || next.clientY < 0 || next.clientX >= window.innerWidth || next.clientY >= window.innerHeight;
      const under = outside ? null : document.elementFromPoint(next.clientX, next.clientY);
      overBin = Boolean(under?.closest("[data-band-bin]"));
      setDrag({ id, outside, overBin });
      if (!under || overBin) {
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
      setDrag(null);
    };
    const up = () => {
      cleanup();
      if (!started) {
        return;
      }
      if (overBin) {
        hideBand(id);
      } else if (outside) {
        void floatBandIfOutside(id);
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

    holder.setPointerCapture(pointer);
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("pointercancel", cancel);
    window.addEventListener("keydown", escape, true);
    stop.current = cleanup;
  };

  /** 마우스를 쓰지 않을 때: 제목에서 Alt+위·아래로 옮기고 Delete로 감춘다. */
  const onKey = (event: KeyboardEvent<HTMLElement>, id: HomeBandId) => {
    if (event.target !== event.currentTarget) {
      return;
    }
    if (event.altKey && (event.key === "ArrowUp" || event.key === "ArrowDown")) {
      event.preventDefault();
      const hidden = asHomeBandsHidden(useSettingsStore.getState().settings.homeBandsHidden);
      const step = event.key === "ArrowUp" ? -1 : 1;
      void useSettingsStore.getState().update({ homeBands: moveVisibleBand(orderNow(), hidden, id, step) });
    } else if (event.key === "Delete") {
      event.preventDefault();
      hideBand(id);
    }
  };

  const handle = (id: HomeBandId) => ({
    "data-band-handle": true,
    tabIndex: 0,
    title: "끌어서 순서 바꾸기 · 밖에 놓으면 띄우기",
    onPointerDown: (event: ReactPointerEvent<HTMLElement>) => begin(event, id),
    onKeyDown: (event: KeyboardEvent<HTMLElement>) => onKey(event, id),
  });

  return { drag, handle };
}
