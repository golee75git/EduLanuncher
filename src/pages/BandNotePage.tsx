import { useEffect, useRef, useState, type PointerEvent as ReactPointerEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { BandBoard } from "../services/bandNoteService";

/** 바탕화면에 띄운 홈 영역. 영역 색 책등에 이름을 세워 적는다. */
export function BandNotePage() {
  const [board, setBoard] = useState<BandBoard | null>(null);
  const grab = useRef<{ x: number; y: number; sx: number; sy: number; moved: boolean } | null>(null);
  const busy = useRef(false);

  useEffect(() => {
    let cancelled = false;
    let stop: (() => void) | undefined;
    const wire = async () => {
      const unlisten = await getCurrentWindow().listen<BandBoard>("band-board", (event) => setBoard(event.payload));
      if (cancelled) {
        unlisten();
        return;
      }
      stop = unlisten;
      const first = await invoke<BandBoard>("band_board");
      if (!cancelled) {
        setBoard(first);
      }
    };
    void wire().catch(() => undefined);
    return () => {
      cancelled = true;
      stop?.();
    };
  }, []);

  useEffect(() => {
    if (!board) {
      return;
    }
    const root = document.documentElement;
    root.dataset.skin = board.skin === "prior" ? "paper" : board.skin;
    if (board.font) {
      root.style.setProperty("--font-sans", `"${board.font}", system-ui, sans-serif`);
    } else {
      root.style.removeProperty("--font-sans");
    }
  }, [board]);

  if (!board) {
    return null;
  }

  const onPointerDown = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (event.button !== 0) {
      return;
    }
    event.currentTarget.setPointerCapture(event.pointerId);
    const scale = window.devicePixelRatio || 1;
    grab.current = {
      x: event.clientX * scale,
      y: event.clientY * scale,
      sx: event.screenX,
      sy: event.screenY,
      moved: false,
    };
  };
  const onPointerMove = (event: ReactPointerEvent<HTMLDivElement>) => {
    const held = grab.current;
    if (!held) {
      return;
    }
    if (!held.moved && Math.hypot(event.screenX - held.sx, event.screenY - held.sy) < 5) {
      return;
    }
    held.moved = true;
    if (busy.current) {
      return;
    }
    busy.current = true;
    void invoke("band_drag", { dx: held.x, dy: held.y }).finally(() => {
      busy.current = false;
    });
  };
  const onPointerUp = () => {
    const held = grab.current;
    grab.current = null;
    if (held?.moved) {
      void invoke("band_drag", { dx: held.x, dy: held.y }).then(() => invoke("band_release"));
    }
  };

  return (
    <div className="band-note" data-note={getCurrentWindow().label.slice("band-".length)}>
      <div
        className="band-spine"
        title="끌어서 옮기기 · 두 번 눌러 접기"
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={onPointerUp}
        onPointerCancel={onPointerUp}
        onDoubleClick={() => void invoke("band_fold", { folded: !board.folded })}
      >
        {board.title}
      </div>
      {board.folded ? null : (
        <div className="band-body">
          <div className="band-acts">
            <button type="button" onClick={() => void invoke("band_return")}>
              돌려놓기
            </button>
          </div>
          {board.rows.length === 0 ? <p className="band-empty">비어 있습니다.</p> : null}
          {board.rows.map((row) => (
            <button
              key={row.id}
              type="button"
              className="band-row"
              title={row.label}
              onClick={() => void invoke("band_pick", { row: row.id })}
            >
              {row.label}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
