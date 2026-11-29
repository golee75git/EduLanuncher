import { listen } from "@tauri-apps/api/event";
import { ArrowLeft } from "lucide-react";
import { useEffect, useState } from "react";
import type { GrantedFile } from "../services/dropSiteService";
import { closePictureDesk, openPictureDesk } from "../services/windowService";

interface PictureWaitPageProps {
  kind: string;
  title: string;
  startFile?: GrantedFile;
  onBack: () => void;
}

interface DeskState {
  open: boolean;
  title: string;
}

export function isPictureTool(id: string): boolean {
  return pictureKind(id) !== "";
}

export function pictureKind(id: string): string {
  if (id === "photo-edit" || id === "tool-photo-edit") return "photo-edit";
  if (id === "photo-caption" || id === "tool-photo-caption") return "photo-caption";
  if (id === "privacy-mask" || id === "tool-privacy-mask") return "privacy-mask";
  if (id === "url-mark" || id === "tool-url-mark") return "url-mark";
  return "";
}

export function PictureWaitPage({ kind, title, startFile, onBack }: PictureWaitPageProps) {
  const [open, setOpen] = useState(true);
  const [note, setNote] = useState("");

  useEffect(() => {
    let gone = false;
    void openPictureDesk({
      kind,
      fileId: startFile?.id ?? "",
      fileName: startFile?.name ?? "",
      title,
    }).catch((error: unknown) => {
      if (!gone) {
        setOpen(false);
        setNote(error instanceof Error && error.message.trim() ? error.message : "사진 창을 열지 못했습니다.");
      }
    });
    const unlisten = listen<DeskState>("picture-desk-state", (event) => {
      setOpen(Boolean(event.payload?.open));
      if (!event.payload?.open) {
        setNote("사진 창을 닫았습니다.");
      }
    });
    return () => {
      gone = true;
      void unlisten.then((stop) => stop());
    };
  }, [kind, startFile?.id, startFile?.name, title]);

  return (
    <div className="flex h-full min-h-0 flex-col bg-paper">
      <header className="flex items-center gap-2 px-3 pt-3">
        <button type="button" className="icon-btn" onClick={onBack} aria-label="뒤로">
          <ArrowLeft className="h-4 w-4" />
        </button>
        <h1 className="min-w-0 flex-1 text-[15px] font-semibold text-desk">{title || "사진"}</h1>
      </header>
      <div className="min-h-0 flex-1 space-y-3 overflow-y-auto p-3">
        <p className="text-sm leading-6 text-desk">
          {open ? "사진 창에서 편집합니다. 이 런처 창은 그대로 둡니다." : "사진 창이 닫혀 있습니다."}
        </p>
        <p className="text-xs leading-5 text-quiet">창을 닫으면 이 화면으로 돌아옵니다. 실행 취소는 사진 창에 있습니다.</p>
        <button
          type="button"
          className="btn-primary"
          onClick={() => {
            setNote("");
            void openPictureDesk({
              kind,
              fileId: startFile?.id ?? "",
              fileName: startFile?.name ?? "",
              title,
            }).catch((error: unknown) => {
              setNote(error instanceof Error && error.message.trim() ? error.message : "사진 창을 열지 못했습니다.");
            });
          }}
        >
          사진 창 앞으로
        </button>
        <button type="button" className="btn-secondary" onClick={() => void closePictureDesk().catch(() => setNote("사진 창을 닫지 못했습니다."))}>
          사진 창 닫기
        </button>
        {note ? <p className="text-sm leading-6 text-desk">{note}</p> : null}
      </div>
    </div>
  );
}
