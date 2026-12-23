/** 런처에서 한동안 마우스와 글쇠를 쓰지 않으면 길잡이를 자동 안내로 연다. */
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useRef } from "react";
import { useGuideStore } from "../../stores/guideStore";

const IDLE_MS = 10 * 60 * 1000;
const CHECK_MS = 5000;
const ACTIVITY = ["pointermove", "pointerdown", "keydown", "wheel", "focus"];

async function panelOnScreen(): Promise<boolean> {
  try {
    const panel = getCurrentWindow();
    return (await panel.isVisible()) && !(await panel.isMinimized());
  } catch {
    // 브라우저 미리보기
    return !document.hidden;
  }
}

/** allowed는 홈이 보이고 다른 알림이나 확인 창이 없을 때만 참이다. */
export function useIdleGuide(allowed: boolean) {
  const ready = useRef(allowed);
  ready.current = allowed;
  useEffect(() => {
    let last = Date.now();
    // 한 번 안내한 뒤에는 다시 쓰기 전까지 또 나오지 않는다.
    let shown = false;
    let cancelled = false;
    const touch = (event: Event) => {
      // 화면 안 입력칸이 스스로 받는 포커스는 사람이 쓴 것으로 보지 않는다.
      if (event.type === "focus" && event.target !== window) {
        return;
      }
      last = Date.now();
      shown = false;
    };
    const check = async () => {
      if (!ready.current || shown || Date.now() - last < IDLE_MS || useGuideStore.getState().open) {
        return;
      }
      // 검색 결과가 펼쳐져 있으면 안내할 곳이 가려져 있다.
      const search = document.querySelector<HTMLInputElement>('.home-search, input[aria-label="검색"]');
      if (search?.value || !(await panelOnScreen()) || cancelled) {
        return;
      }
      shown = true;
      useGuideStore.getState().start(true);
    };
    ACTIVITY.forEach((name) => window.addEventListener(name, touch, true));
    const timer = window.setInterval(() => void check(), CHECK_MS);
    return () => {
      cancelled = true;
      window.clearInterval(timer);
      ACTIVITY.forEach((name) => window.removeEventListener(name, touch, true));
    };
  }, []);
}
