import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { useSettingsStore } from "../../stores/settingsStore";

type DeskPayload = { side?: string; ready?: boolean; n?: number };
type DeskRow = { ready: boolean; n: number };

const closed: DeskRow = { ready: false, n: 0 };

function label(row: DeskRow): string {
  return row.ready ? `${row.n}건` : "로그인 안됨";
}

export function DeskCountBar() {
  const on = useSettingsStore((state) => state.settings.showDeskCounts);
  const [fine, setFine] = useState<DeskRow>(closed);
  const [neis, setNeis] = useState<DeskRow>(closed);

  useEffect(() => {
    if (!on) return;
    setFine(closed);
    setNeis(closed);
    let stop = () => {};
    let live = true;
    void listen<DeskPayload>("desk-line", (event) => {
      const row = event.payload;
      if (!row || (row.side !== "fine" && row.side !== "neis")) return;
      const next = row.ready === true ? { ready: true, n: typeof row.n === "number" ? row.n : 0 } : closed;
      if (row.side === "fine") setFine(next);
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
    <p className="mx-auto w-full max-w-[600px] shrink-0 bg-paper px-7 pb-1 text-[11px] text-desk">
      K-에듀파인: {label(fine)} · 나이스: {label(neis)}
    </p>
  );
}
