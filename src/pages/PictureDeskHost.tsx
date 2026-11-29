import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useState } from "react";
import type { GrantedFile } from "../services/dropSiteService";
import { PhotoCaptionPage } from "./PhotoCaptionPage";
import { PhotoEditPage } from "./PhotoEditPage";
import { PrivacyMaskPage } from "./PrivacyMaskPage";
import { UrlMarkPage } from "./UrlMarkPage";

interface DeskCard {
  kind: string;
  fileId: string;
  fileName: string;
  title: string;
  open: boolean;
}

function asKind(value: string): "photo-edit" | "photo-caption" | "privacy-mask" | "url-mark" | null {
  if (value === "photo-edit" || value === "photo-caption" || value === "privacy-mask" || value === "url-mark") {
    return value;
  }
  return null;
}

function startFile(card: DeskCard | null): GrantedFile | undefined {
  if (!card || !/^[0-9a-f]{16}$/.test(card.fileId)) {
    return undefined;
  }
  const name = card.fileName.trim().slice(0, 80);
  return { id: card.fileId, name: name || "그림" };
}

export function PictureDeskHost() {
  const [card, setCard] = useState<DeskCard | null>(null);

  useEffect(() => {
    let stop = () => {};
    void invoke<DeskCard>("picture_desk_card")
      .then((next) => setCard(next))
      .catch(() => setCard(null));
    void listen<DeskCard>("picture-desk-open", (event) => {
      setCard(event.payload);
    }).then((unlisten) => {
      stop = unlisten;
    });
    return () => stop();
  }, []);

  const close = () => {
    void getCurrentWindow().close();
  };
  const kind = asKind(card?.kind ?? "");
  const file = startFile(card);
  const title = card?.title ?? "";
  if (!kind) {
    return (
      <div className="flex h-full items-center justify-center bg-paper p-4 text-sm text-desk">
        사진 창을 열지 못했습니다.
      </div>
    );
  }
  if (kind === "photo-edit") {
    return <PhotoEditPage key={`${kind}-${file?.id ?? ""}`} title={title} startFile={file} onBack={close} />;
  }
  if (kind === "photo-caption") {
    return <PhotoCaptionPage key={`${kind}-${file?.id ?? ""}`} title={title} startFile={file} onBack={close} />;
  }
  if (kind === "privacy-mask") {
    return <PrivacyMaskPage key={`${kind}-${file?.id ?? ""}`} title={title} startFile={file} onBack={close} />;
  }
  return <UrlMarkPage key={`${kind}-${file?.id ?? ""}`} title={title} startFile={file} onBack={close} />;
}
