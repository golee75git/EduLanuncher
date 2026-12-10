import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { useSettingsStore } from "../../stores/settingsStore";

type DeskPayload = { side?: string; ready?: boolean; n?: number };
type DeskRow = { ready: boolean; n: number };

const closed: DeskRow = { ready: false, n: 0 };

function label(row: DeskRow): string {
  return row.ready ? `${row.n}건` : "로그인 안됨";
}

function named(title: string, row: DeskRow): string {
  return row.ready ? `${title} ${row.n}건` : `${title} 로그인 안됨`;
}

function countChip(text: string, ready: boolean) {
  const tone = ready ? "bg-ink-soft" : "bg-zone-alert";
  return <span className={`rounded px-1 ${tone}`}>{text}</span>;
}

export function DeskCountBar() {
  const on = useSettingsStore((state) => state.settings.showDeskCounts);
  const [fine, setFine] = useState<DeskRow>(closed);
  const [move, setMove] = useState<DeskRow>(closed);
  const [neis, setNeis] = useState<DeskRow>(closed);
  const [data, setData] = useState<DeskRow>(closed);
  const [reloadNote, setReloadNote] = useState(false);

  useEffect(() => {
    if (!on) return;
    setFine(closed);
    setMove(closed);
    setNeis(closed);
    setData(closed);
    let stop = () => {};
    let stopScripts = () => {};
    let live = true;
    void invoke<boolean>("desk_script_note")
      .then((reload) => {
        if (live && reload) setReloadNote(true);
      })
      .catch(() => {});
    void listen("desk-scripts", () => {
      if (live) setReloadNote(true);
    }).then((unlisten) => {
      if (!live) {
        unlisten();
        return;
      }
      stopScripts = unlisten;
    });
    void listen<DeskPayload>("desk-line", (event) => {
      const row = event.payload;
      if (!row || (row.side !== "fine" && row.side !== "move" && row.side !== "neis" && row.side !== "data")) return;
      const next = row.ready === true ? { ready: true, n: typeof row.n === "number" ? row.n : 0 } : closed;
      if (row.side === "fine") setFine(next);
      else if (row.side === "move") setMove(next);
      else if (row.side === "data") setData(next);
      else setNeis(next);
    }).then((unlisten) => {
      if (!live) {
        unlisten();
        return;
      }
      stop = unlisten;
    });
    return () => {
      live = false;
      stop();
      stopScripts();
    };
  }, [on]);

  if (!on) return null;
  return (
    <div className="mx-auto mb-1 w-full max-w-[600px] shrink-0 rounded-md border border-line bg-card px-7 py-1.5 text-[11px] leading-5 text-desk">
      <p>
        K-에듀파인: {countChip(named("결재", fine), fine.ready)}, {countChip(named("진행", move), move.ready)} · 나이스:{" "}
        {countChip(label(neis), neis.ready)} · 교육행정데이터통합관리: {countChip(label(data), data.ready)}
      </p>
      {reloadNote ? (
        <p>
          확장 파일을 설치본으로 다시 두었습니다. 주소창에 edge://extensions 를 입력하고 업무 건수 줄의 다시 로드를 누른 뒤
          업무 화면을 새로고침하세요.
        </p>
      ) : null}
    </div>
  );
}
