import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useState } from "react";

interface LookCard {
  title: string;
  png: string;
}

function isPng(value: string): boolean {
  return value.startsWith("data:image/png;base64,") && value.length < 4_000_000;
}

export function PictureLookPage() {
  const [card, setCard] = useState<LookCard | null>(null);

  useEffect(() => {
    let stop = () => {};
    void invoke<LookCard>("picture_look_image")
      .then((next) => setCard(next))
      .catch(() => setCard(null));
    void listen<LookCard>("picture-look", (event) => {
      setCard(event.payload);
    }).then((unlisten) => {
      stop = unlisten;
    });
    return () => stop();
  }, []);

  const png = card && isPng(card.png) ? card.png : "";
  return (
    <div className="flex h-full min-h-0 flex-col bg-paper">
      <header className="flex items-center gap-2 px-3 pt-3">
        <h1 className="min-w-0 flex-1 text-[15px] font-semibold text-desk">{card?.title || "미리보기"}</h1>
        <button type="button" className="btn-secondary h-8 px-2 text-xs" onClick={() => void getCurrentWindow().close()}>
          닫기
        </button>
      </header>
      <div className="min-h-0 flex-1 overflow-auto p-3">
        {png ? (
          <img src={png} alt="크게 본 미리보기" className="mx-auto block max-w-none" />
        ) : (
          <p className="text-sm text-desk">보여줄 미리보기가 없습니다.</p>
        )}
      </div>
    </div>
  );
}
