import { useEffect } from "react";

/** 끌 때 커서 곁에 뜨는 작은 안내 창. 바탕은 비워 두고 글자 상자만 그린다. */
export function DragTipPage() {
  useEffect(() => {
    const { documentElement, body } = document;
    documentElement.style.background = "transparent";
    body.style.background = "transparent";
    body.style.overflow = "hidden";
  }, []);
  return (
    <div className="flex h-screen w-screen items-center justify-center">
      <div className="whitespace-nowrap rounded-full bg-ink px-3.5 py-1.5 text-xs font-bold text-paper shadow-md">
        놓으면 바탕화면에 띄웁니다
      </div>
    </div>
  );
}
