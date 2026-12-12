import { useState } from "react";
import { ReceivedRow } from "./ReceivedRow";
import { useReceived } from "./useReceived";

interface ReceivedPanelProps {
  limit: number;
  onMore: () => void;
}

/** 검색 결과 위에 두는 짧은 목록. 읽을 것이 없으면 그리지 않는다. */
export function ReceivedPanel({ limit, onMore }: ReceivedPanelProps) {
  const { list, failed, reload } = useReceived(limit);
  const [note, setNote] = useState("");
  if (failed || !list) {
    return null;
  }
  return (
    <section className="mb-3">
      <div className="mb-1 flex items-center justify-between">
        <h2 className="text-xs font-semibold text-desk">받은 파일</h2>
        <button type="button" className="rounded-full px-2 py-0.5 text-[11px] font-medium text-ink hover:bg-ink-soft" onClick={onMore}>
          더보기
        </button>
      </div>
      {list.files.length === 0 ? (
        <p className="text-xs text-quiet">받은 파일이 없습니다.</p>
      ) : (
        <ul className="card-surface divide-y divide-line/70">
          {list.files.map((file) => (
            <ReceivedRow key={file.folderId + file.name} file={file} onNote={setNote} onGone={() => void reload()} />
          ))}
        </ul>
      )}
      {note ? <p className="mt-1 text-xs text-quiet">{note}</p> : null}
    </section>
  );
}
