import { FolderOpen } from "lucide-react";
import { timeLabel } from "../services/receivedGroups";
import { openReceived, openReceivedPlace, type ReceivedFile } from "../services/receivedService";
import { ToolGlyph } from "./ToolGlyph";

interface ReceivedRowProps {
  file: ReceivedFile;
  onNote: (note: string) => void;
  onGone: () => void;
}

export function ReceivedRow({ file, onNote, onGone }: ReceivedRowProps) {
  const settle = (work: ReturnType<typeof openReceived>) => {
    void work
      .then((result) => {
        if (result.ok) {
          return;
        }
        if (result.error === "missing") {
          onNote("파일이 없습니다.");
          onGone();
          return;
        }
        onNote("열 수 없습니다.");
      })
      .catch(() => onNote("열 수 없습니다."));
  };
  const openPlace = () => settle(openReceivedPlace(file.folderId));
  const open = () => {
    // 실행될 수 있는 형식은 실수로 열리지 않게 폴더에서 보여 주기만 한다.
    if (file.folderOnly) {
      onNote("이 형식은 폴더에서 확인하세요.");
      openPlace();
      return;
    }
    onNote("");
    settle(openReceived(file.launchId));
  };

  return (
    <li className="flex items-center gap-2 px-3 py-2">
      <span className="flex h-4 w-4 shrink-0 items-center justify-center">
        <ToolGlyph icon="file" iconImage={file.iconImage} className="h-4 w-4 text-quiet" />
      </span>
      <button type="button" className="min-w-0 flex-1 truncate text-left text-sm text-desk" title={`${file.place}\\${file.name}`} onClick={open}>
        {file.name}
      </button>
      <span className="shrink-0 text-[11px] text-quiet">{timeLabel(file.arrivedMs, Date.now())}</span>
      <button type="button" className="icon-btn p-1" aria-label="폴더 열기" title="폴더 열기" onClick={openPlace}>
        <FolderOpen className="h-4 w-4" aria-hidden="true" />
      </button>
    </li>
  );
}
