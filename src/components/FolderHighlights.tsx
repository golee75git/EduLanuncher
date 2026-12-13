import { Folder } from "lucide-react";
import { useState } from "react";
import { timeLabel } from "../services/receivedGroups";
import { openReceivedPlace, type FileKind, type WorkPlace } from "../services/receivedService";
import { ReceivedRow } from "./ReceivedRow";
import { useReceived } from "./useReceived";

type Tab = "received" | "edited" | "places";

const TABS: { id: Tab; label: string; empty: string }[] = [
  { id: "received", label: "받은 파일", empty: "받은 파일이 없습니다." },
  { id: "edited", label: "수정한 파일", empty: "최근에 수정한 문서가 없습니다." },
  { id: "places", label: "작업한 폴더", empty: "최근에 작업한 폴더가 없습니다." },
];
const ROWS = 3;

/** 폴더 화면 맨 위의 세 탭. 아래의 넣어 둔 폴더가 가려지지 않게 세 줄만 보여 준다. */
export function FolderHighlights({ onMore }: { onMore: (kind: FileKind) => void }) {
  const [tab, setTab] = useState<Tab>("received");
  const current = TABS.find((item) => item.id === tab) ?? TABS[0];
  // 소개 사이트의 미리보기에는 읽을 PC 폴더가 없다.
  if (!("__TAURI_INTERNALS__" in window)) {
    return null;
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
        {tab === "places" ? null : (
          <button
            type="button"
            className="ml-auto rounded-full px-2 py-0.5 text-[11px] font-medium text-ink hover:bg-ink-soft"
            onClick={() => onMore(tab)}
          >
            더보기
          </button>
        )}
      </div>
      {/* 탭마다 새로 읽는다. 앞 탭의 임시 번호는 쓰지 않는다. */}
      <TabRows key={tab} tab={tab} empty={current.empty} />
    </section>
  );
}

function TabRows({ tab, empty }: { tab: Tab; empty: string }) {
  const { list, failed, reload } = useReceived(ROWS, tab === "received" ? "received" : "edited");
  const [note, setNote] = useState("");
  if (failed) {
    return <p className="text-xs text-quiet">목록을 읽지 못했습니다.</p>;
  }
  if (!list) {
    return <p className="text-xs text-quiet">읽는 중입니다.</p>;
  }
  const places = tab === "places" ? list.places.slice(0, ROWS) : [];
  const files = tab === "places" ? [] : list.files;
  return (
    <>
      {places.length === 0 && files.length === 0 ? (
        <p className="text-xs text-quiet">{empty}</p>
      ) : (
        <ul className="skin-rows card-surface divide-y divide-line/70">
          {files.map((file) => (
            <ReceivedRow key={file.folderId + file.name} file={file} onNote={setNote} onGone={() => void reload()} />
          ))}
          {places.map((place) => (
            <PlaceRow key={place.id} place={place} onNote={setNote} />
          ))}
        </ul>
      )}
      {note ? <p className="mt-1 text-xs text-quiet">{note}</p> : null}
    </>
  );
}

function PlaceRow({ place, onNote }: { place: WorkPlace; onNote: (note: string) => void }) {
  const open = () => {
    onNote("");
    void openReceivedPlace(place.id)
      .then((result) => onNote(result.ok ? "" : "폴더를 열 수 없습니다."))
      .catch(() => onNote("폴더를 열 수 없습니다."));
  };
  return (
    <li>
      <button type="button" className="flex w-full items-center gap-2 px-3 py-2 text-left" title={place.place} onClick={open}>
        <Folder className="h-4 w-4 shrink-0 text-ink" aria-hidden="true" />
        <span className="min-w-0 flex-1 truncate text-sm text-desk">{place.name}</span>
        <span className="shrink-0 text-[11px] text-quiet">{timeLabel(place.arrivedMs, Date.now())}</span>
      </button>
    </li>
  );
}
