/** AI콩이 서는 자리와 마우스로 끌어 옮기기. */
import { useRef, useState, type PointerEvent } from "react";
import type { KongSpot } from "../../types/settings";

export const BOT_W = 80;
export const BOT_H = 99;
/** 쉴 때는 내용을 덜 가리도록 작게 선다. */
export const REST_W = 56;
export const REST_H = 69;

export interface Point {
  x: number;
  y: number;
}

const inside = (value: number, max: number) => Math.min(Math.max(value, 0), Math.max(0, max));

/** 쉬는 자리의 왼쪽 위. 옮긴 적이 없으면 오른쪽 아래의 길잡이·개선의견 바로 위다. */
export function restPoint(stage: DOMRect, saved: KongSpot | null): Point {
  if (saved) {
    return {
      x: inside(stage.width - saved.right - REST_W, stage.width - REST_W),
      y: inside(stage.height - saved.bottom - REST_H, stage.height - REST_H),
    };
  }
  const link = document.querySelector('[data-guide="guide-link"]')?.getBoundingClientRect();
  const floor = link ? link.top - stage.top : stage.height - 24;
  return { x: inside(stage.width - REST_W - 18, stage.width - REST_W), y: inside(floor - REST_H - 2, stage.height - REST_H) };
}

/** 캐릭터를 끌면 따라오고, 끌지 않고 눌렀다 떼면 누른 것으로 본다. */
export function useKongDrag(handlers: { onStart?: () => void; onDrop: (at: Point) => void; onTap: () => void }) {
  const grab = useRef<{ px: number; py: number; from: Point; max: Point; at: Point | null } | null>(null);
  const [drag, setDrag] = useState<Point | null>(null);

  const finish = (tapped: boolean) => {
    const held = grab.current;
    if (!held) {
      return;
    }
    grab.current = null;
    setDrag(null);
    if (held.at) {
      handlers.onDrop(held.at);
    } else if (tapped) {
      handlers.onTap();
    }
  };

  return {
    drag,
    bind: {
      onPointerDown: (event: PointerEvent<HTMLElement>) => {
        const bot = event.currentTarget;
        const stage = bot.parentElement?.getBoundingClientRect();
        if (event.button !== 0 || !stage) {
          return;
        }
        event.preventDefault();
        const rect = bot.getBoundingClientRect();
        grab.current = {
          px: event.clientX,
          py: event.clientY,
          from: { x: rect.left - stage.left, y: rect.top - stage.top },
          max: { x: stage.width - bot.offsetWidth, y: stage.height - bot.offsetHeight },
          at: null,
        };
        bot.setPointerCapture(event.pointerId);
      },
      onPointerMove: (event: PointerEvent<HTMLElement>) => {
        const held = grab.current;
        if (!held) {
          return;
        }
        const dx = event.clientX - held.px;
        const dy = event.clientY - held.py;
        if (!held.at) {
          if (Math.hypot(dx, dy) < 5) {
            return;
          }
          handlers.onStart?.();
        }
        held.at = { x: inside(held.from.x + dx, held.max.x), y: inside(held.from.y + dy, held.max.y) };
        setDrag(held.at);
      },
      onPointerUp: () => finish(true),
      onPointerCancel: () => finish(false),
    },
  };
}
