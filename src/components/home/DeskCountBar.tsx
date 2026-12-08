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

export function DeskCountBar() {
  const on = useSettingsStore((state) => state.settings.showDeskCounts);
  const [fine, setFine] = useState<DeskRow>(closed);
  const [move, setMove] = useState<DeskRow>(closed);
  const [neis, setNeis] = useState<DeskRow>(closed);
  const [data, setData] = useState<DeskRow>(closed);

  useEffect(() => {
    if (!on) return;
    setFine(closed);
    setMove(closed);
    setNeis(closed);
    setData(closed);
    let stop = () => {};
    let live = true;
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
    };
  }, [on]);

  if (!on) return null;
  return (
    <p className="mx-auto mb-1 w-full max-w-[600px] shrink-0 rounded-md border border-line bg-card px-7 py-1.5 text-[11px] leading-5 text-desk">
      K-에듀파인: {named("결재", fine)}, {named("진행", move)} · 나이스: {label(neis)} · 교육행정데이터통합관리: {label(data)}
    </p>
  );
}
