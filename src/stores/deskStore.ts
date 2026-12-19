import { useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { create } from "zustand";
import { useSettingsStore } from "./settingsStore";

export type DeskSide = "fine" | "move" | "neis" | "data";
export type DeskRow = { ready: boolean; n: number };
type DeskPayload = { side?: string; ready?: boolean; n?: number };

export const closedRow: DeskRow = { ready: false, n: 0 };

export interface DeskLines {
  rows: Record<DeskSide, DeskRow>;
  reloadNote: boolean;
}

function closedRows(): Record<DeskSide, DeskRow> {
  return { fine: closedRow, move: closedRow, neis: closedRow, data: closedRow };
}

export const useDeskStore = create<DeskLines>(() => ({ rows: closedRows(), reloadNote: false }));

/**
 * 결재 건수를 받는다. 결재 칸이 띄워지거나 감춰져도 이어 받도록 패널에서 한 번만 쓴다.
 */
export function useDeskLines(active: boolean): void {
  const on = useSettingsStore((state) => state.settings.showDeskCounts);

  useEffect(() => {
    if (!active || !on) {
      return;
    }
    useDeskStore.setState({ rows: closedRows() });
    let stop = () => {};
    let stopScripts = () => {};
    let live = true;
    void invoke<boolean>("desk_script_note")
      .then((reload) => {
        if (live && reload) useDeskStore.setState({ reloadNote: true });
      })
      .catch(() => {});
    void listen("desk-scripts", () => {
      if (live) useDeskStore.setState({ reloadNote: true });
    })
      .then((unlisten) => {
        if (!live) {
          unlisten();
          return;
        }
        stopScripts = unlisten;
      })
      .catch(() => {});
    void listen<DeskPayload>("desk-line", (event) => {
      const row = event.payload;
      const side = row?.side;
      if (side !== "fine" && side !== "move" && side !== "neis" && side !== "data") return;
      const next = row.ready === true ? { ready: true, n: typeof row.n === "number" ? row.n : 0 } : closedRow;
      useDeskStore.setState((state) => ({ rows: { ...state.rows, [side]: next } }));
    })
      .then((unlisten) => {
        if (!live) {
          unlisten();
          return;
        }
        stop = unlisten;
      })
      .catch(() => {});
    return () => {
      live = false;
      stop();
      stopScripts();
    };
  }, [active, on]);
}
