import { ArrowLeft, RefreshCw, X } from "lucide-react";
import { useState } from "react";
import { ReceivedRow } from "../components/ReceivedRow";
import { useReceived } from "../components/useReceived";
import { dayGroup, type DayGroup } from "../services/receivedGroups";
import { addReceivedFolder, removeReceivedFolder, type FileKind } from "../services/receivedService";

const GROUPS: DayGroup[] = ["오늘", "어제", "이번 주", "이전"];

export function ReceivedPage({ kind = "received", onBack }: { kind?: FileKind; onBack: () => void }) {
  const { list, failed, reload } = useReceived(30, kind);
  const received = kind === "received";
  const title = received ? "받은 파일" : "수정한 파일";
  const [filter, setFilter] = useState("");
  const [note, setNote] = useState("");

  const needle = filter.trim().toLowerCase();
  const files = (list?.files ?? []).filter((file) => file.name.toLowerCase().includes(needle));
  const now = Date.now();

  const change = (work: Promise<unknown>) => {
    setNote("");
    void work
      .then(() => reload())
      .catch((error: unknown) => setNote(typeof error === "string" ? error : "폴더를 바꾸지 못했습니다."));
  };

  return (
    <div className="flex h-full min-h-0 flex-col bg-paper">
      <header className="flex items-center gap-2 px-3 pt-3">
        <button type="button" className="icon-btn" onClick={onBack} aria-label="뒤로">
          <ArrowLeft className="h-4 w-4" />
        </button>
        <h1 className="min-w-0 flex-1 text-[15px] font-semibold text-desk">{title}</h1>
        <button type="button" className="icon-btn" onClick={() => void reload()} aria-label="새로 고침" title="새로 고침">
          <RefreshCw className="h-4 w-4" />
        </button>
      </header>
      <div className="flex items-center gap-2 px-3 pt-2">
        <input
          className="min-w-0 flex-1 rounded-lg border border-line bg-card px-2 py-1.5 text-sm text-desk"
          placeholder="이름으로 거르기"
          value={filter}
          onChange={(event) => setFilter(event.target.value)}
        />
        {received ? (
          <button type="button" className="btn-secondary h-8 w-auto px-2" onClick={() => change(addReceivedFolder())}>
            + 폴더
          </button>
        ) : null}
      </div>
      <div className="min-h-0 flex-1 space-y-3 overflow-y-auto p-3">
        {note ? <p className="text-sm text-quiet">{note}</p> : null}
        {failed ? <p className="text-sm text-desk">{title}을 읽지 못했습니다.</p> : null}
        {list && files.length === 0 ? (
          <p className="text-sm text-quiet">{needle ? "이름이 일치하는 파일이 없습니다." : `${title}이 없습니다.`}</p>
        ) : null}
        {GROUPS.map((group) => {
          const rows = files.filter((file) => dayGroup(file.arrivedMs, now) === group);
          return rows.length === 0 ? null : (
            <section key={group}>
              <h2 className="mb-1 text-xs font-semibold text-desk">{group}</h2>
              <ul className="card-surface divide-y divide-line/70">
                {rows.map((file) => (
                  <ReceivedRow key={file.folderId + file.name} file={file} onNote={setNote} onGone={() => void reload()} />
                ))}
              </ul>
            </section>
          );
        })}
        {list && received ? (
          <div className="flex flex-wrap items-center gap-1 text-[11px] text-quiet">
            <span>보는 폴더:</span>
            {list.folders.length === 0 ? <span>없음. + 폴더로 넣어 주세요.</span> : null}
            {list.folders.map((folder) => (
              <span key={folder.id} className="flex items-center gap-0.5 rounded-full bg-ink-soft px-2 py-0.5 text-desk">
                {folder.label}
                <button type="button" aria-label={`${folder.label} 빼기`} title="목록에서 빼기" onClick={() => change(removeReceivedFolder(folder.id))}>
                  <X className="h-3 w-3" aria-hidden="true" />
                </button>
              </span>
            ))}
          </div>
        ) : null}
      </div>
    </div>
  );
}
