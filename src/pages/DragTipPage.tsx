import { ArrowUpRight } from "lucide-react";
import { useEffect } from "react";
import { loadSettings } from "../services/storageService";

/** 끌 때 커서 곁에 뜨는 작은 안내 창. 바탕은 비워 두고, 모양은 쓰는 스킨을 따른다. */
export function DragTipPage() {
  useEffect(() => {
    let cancelled = false;
    void (async () => {
      try {
        const settings = await loadSettings();
        if (cancelled) {
          return;
        }
        const root = document.documentElement;
        root.dataset.skin = settings.panelSkin === "prior" ? "paper" : settings.panelSkin;
        if (settings.uiFont) {
          root.style.setProperty("--font-sans", `"${settings.uiFont}", system-ui, sans-serif`);
        }
      } catch {
        // 설정을 못 읽으면 기본 스킨 모양으로 둔다.
      }
    })();
    return () => {
      cancelled = true;
    };
  }, []);
  return (
    <>
      {/* 첫 그림부터 투명이어야 창 둘레에 네모가 비치지 않는다. */}
      <style>{"html,body,#root{background:transparent!important;overflow:hidden}"}</style>
      <div className="flex h-screen w-screen items-center justify-center">
        <div className="drag-tip">
          <span className="drag-tip-mark">
            <ArrowUpRight aria-hidden="true" />
          </span>
          여기로 이동
        </div>
      </div>
    </>
  );
}
