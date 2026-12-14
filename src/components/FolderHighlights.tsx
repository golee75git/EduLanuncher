import { useState, type ReactNode } from "react";
import type { FileKind } from "../services/receivedService";
import { ReceivedRow } from "./ReceivedRow";
import { useReceived } from "./useReceived";

type Tab = "folders" | "received" | "edited";

const TABS: { id: Tab; label: string; empty: string }[] = [
  { id: "folders", label: "폴더", empty: "" },
  { id: "received", label: "받은 파일", empty: "받은 파일이 없습니다." },
  { id: "edited", label: "수정한 파일", empty: "최근에 수정한 문서가 없습니다." },
];
const ROWS = 3;

/** 폴더 화면의 책갈피. 처음에는 넣어 둔 폴더(`children`)가 맨 위에 보인다. */
export function FolderHighlights({ onMore, children }: { onMore: (kind: FileKind) => void; children: ReactNode }) {
  const [tab, setTab] = useState<Tab>("folders");
  const current = TABS.find((item) => item.id === tab) ?? TABS[0];
  // 소개 사이트의 미리보기에는 읽을 PC 폴더가 없다.
  if (!("__TAURI_INTERNALS__" in window)) {
    return <>{children}</>;
  }
  return (
    <section className="mb-3">
      <div className="skin-tabs mb-1 flex items-center gap-1" role="tablist">
        {TABS.map((item) => (
          <button
            key={item.id}
            type="button"
            role="tab"
            aria-selected={tab === item.id}
            className={`skin-tab rounded-full px-2.5 py-1 text-[11px] font-medium ${tab === item.id ? "bg-ink text-white" : "text-ink hover:bg-ink-soft"}`}
            onClick={() => setTab(item.id)}
          >
            {item.label}
          </button>
        ))}
        {tab === "folders" ? null : (
          <button
            type="button"
            className="ml-auto rounded-full px-2 py-0.5 text-[11px] font-medium text-ink hover:bg-ink-soft"
            onClick={() => onMore(tab)}
          >
            더보기
          </button>
        )}
      </div>
      {/* 파일 탭은 고를 때마다 새로 읽는다. 앞 탭의 임시 번호는 쓰지 않는다. */}
      {tab === "folders" ? children : <TabRows key={tab} tab={tab} empty={current.empty} />}
    </section>
  );
}

function TabRows({ tab, empty }: { tab: FileKind; empty: string }) {
  const { list, failed, reload } = useReceived(ROWS, tab);
  const [note, setNote] = useState("");
  if (failed) {
    return <p className="text-xs text-quiet">목록을 읽지 못했습니다.</p>;
  }
  if (!list) {
    return <p className="text-xs text-quiet">읽는 중입니다.</p>;
  }
  return (
    <>
      {list.files.length === 0 ? (
        <p className="text-xs text-quiet">{empty}</p>
      ) : (
        <ul className="skin-rows card-surface divide-y divide-line/70">
          {list.files.map((file) => (
            <ReceivedRow key={file.folderId + file.name} file={file} onNote={setNote} onGone={() => void reload()} />
          ))}
        </ul>
      )}
      {note ? <p className="mt-1 text-xs text-quiet">{note}</p> : null}
    </>
  );
}
