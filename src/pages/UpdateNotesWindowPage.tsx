import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useState } from "react";
import { APP_CONFIG } from "../config/app";
import { launchQuickUrl } from "../services/launcherService";
import {
  installNewerRelease,
  isReleaseNewer,
  readLatestReleaseTag,
  readReleaseHistory,
  releaseSetupAddress,
  type ReleaseNote,
} from "../services/releaseCheckService";
import "../update-window.css";

function closeWindow(): void {
  void getCurrentWindow().close();
}

function ReleaseItem({ note, mark }: { note: ReleaseNote; mark?: string }) {
  const [version] = note.tag.split("-");
  return (
    <li className="up-item">
      <div className="up-mark">
        <b>{version}</b>
        <span>{note.date}</span>
        {mark ? <em>{mark}</em> : null}
      </div>
      <p className="up-body">{note.body || "적힌 내역이 없습니다."}</p>
    </li>
  );
}

/** 새 버전이 있을 때 뜨는 별도 창. 내역을 보여 주고 업그레이드할지 묻는다. */
export function UpdateNotesWindowPage() {
  const [notes, setNotes] = useState<ReleaseNote[] | null>(null);
  const [latest, setLatest] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState("");
  const [showOlder, setShowOlder] = useState(false);

  useEffect(() => {
    let cancelled = false;
    void (async () => {
      const list = await readReleaseHistory();
      const tag = list[0]?.tag ?? (await readLatestReleaseTag());
      if (!cancelled) {
        setNotes(list);
        setLatest(tag);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, []);

  const current = APP_CONFIG.version;
  const newer = (notes ?? []).filter((note) => isReleaseNewer(note.tag, current));
  const older = (notes ?? []).filter((note) => !isReleaseNewer(note.tag, current));
  const hasNewer = Boolean(latest && isReleaseNewer(latest, current));

  const upgrade = () => {
    if (!latest || busy) {
      return;
    }
    setBusy(true);
    setMessage("설치 파일을 내려받습니다. 곧 설치 창이 열립니다.");
    void installNewerRelease(latest).catch((error: unknown) => {
      setBusy(false);
      setMessage(typeof error === "string" ? error : error instanceof Error ? error.message : "설치 파일을 받지 못했습니다.");
    });
  };

  return (
    <div className="up-page flex h-full min-h-0 flex-col bg-paper">
      <header className="up-head">
        <h1>
          {notes === null ? "새 버전 내역을 불러오는 중..." : hasNewer ? `새 버전 ${latest}` : "업그레이드 안내"}
        </h1>
        <p>
          이 PC 버전 {current}
          {newer.length > 0 ? ` · 그 뒤 바뀐 버전 ${newer.length}개` : ""}
        </p>
      </header>

      <div className="up-scroll min-h-0 flex-1 overflow-y-auto">
        {notes !== null && notes.length === 0 ? (
          <p className="up-empty">바뀐 내역을 가져오지 못했습니다. 인터넷 연결을 확인하세요.</p>
        ) : null}
        <ul className="up-list">
          {newer.map((note, index) => (
            <ReleaseItem key={note.tag} note={note} mark={index === 0 ? "최신" : undefined} />
          ))}
        </ul>
        {older.length > 0 ? (
          <>
            <button type="button" className="up-more" aria-expanded={showOlder} onClick={() => setShowOlder((open) => !open)}>
              {showOlder ? "이전 버전 내역 접기" : "이전 버전 내역 보기"}
            </button>
            {showOlder ? (
              <ul className="up-list up-older">
                {older.map((note) => (
                  <ReleaseItem key={note.tag} note={note} mark={note.tag === current ? "이 PC" : undefined} />
                ))}
              </ul>
            ) : null}
          </>
        ) : null}
      </div>

      <footer className="up-foot">
        <p className="up-ask">지금 업그레이드할까요?</p>
        <p className="up-help" role="status">
          {message || "진행하면 설치 파일을 이 설치 폴더에 저장하고 설치 창을 엽니다."}
        </p>
        <div className="up-actions">
          <button type="button" className="up-link" onClick={() => void launchQuickUrl(APP_CONFIG.manualUrl)}>
            설치 매뉴얼
          </button>
          <button type="button" className="up-later" onClick={closeWindow} disabled={busy}>
            나중에
          </button>
          <button
            type="button"
            className="up-go btn-primary"
            onClick={upgrade}
            disabled={busy || !hasNewer || !latest || !releaseSetupAddress(latest)}
          >
            {busy ? "받는 중..." : "업그레이드 진행"}
          </button>
        </div>
      </footer>
    </div>
  );
}
