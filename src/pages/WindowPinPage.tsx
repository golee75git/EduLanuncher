import { listen } from "@tauri-apps/api/event";
import { AppWindow, ArrowLeft } from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import {
  clearPinWords,
  listPinWindows,
  placePinArea,
  placePinWords,
  releaseWindowPins,
  revealPinWindow,
  setWindowPin,
  type PinBoard,
  type PinState,
} from "../services/windowPinService";
import { desktopShell } from "../services/windowService";

interface WindowPinPageProps {
  onBack: () => void;
}

const STATE_NOTE: Record<PinState, string> = {
  free: "",
  ours: "맨 앞에 있음",
  other: "항상 위",
};

const HEAD_BUTTON =
  "rounded-full border border-line px-2.5 py-1 text-xs text-desk transition-colors duration-150 hover:border-ink/30 hover:bg-ink-soft/50 disabled:opacity-40";

/** 숫자는 `window_pin.rs`의 `area_cells`와 같다. 오른쪽·아래는 포함하지 않는다. */
const AREAS: { name: string; cells: [number, number, number, number][] }[] = [
  {
    name: "네 칸",
    cells: [
      [0, 0, 6, 6],
      [6, 0, 12, 6],
      [0, 6, 6, 12],
      [6, 6, 12, 12],
    ],
  },
  {
    name: "여덟 칸",
    cells: [
      [0, 0, 3, 6],
      [3, 0, 6, 6],
      [6, 0, 9, 6],
      [9, 0, 12, 6],
      [0, 6, 3, 12],
      [3, 6, 6, 12],
      [6, 6, 9, 12],
      [9, 6, 12, 12],
    ],
  },
  {
    name: "여섯 칸",
    cells: [
      [0, 0, 4, 6],
      [4, 0, 8, 6],
      [8, 0, 12, 6],
      [0, 6, 4, 12],
      [4, 6, 8, 12],
      [8, 6, 12, 12],
    ],
  },
  {
    name: "세로 세 칸",
    cells: [
      [0, 0, 4, 12],
      [4, 0, 8, 12],
      [8, 0, 12, 12],
    ],
  },
  {
    name: "왼쪽 길게",
    cells: [
      [0, 0, 6, 12],
      [6, 0, 9, 12],
      [9, 0, 12, 12],
    ],
  },
  {
    name: "오른쪽 위아래",
    cells: [
      [0, 0, 6, 12],
      [6, 0, 12, 6],
      [6, 6, 12, 12],
    ],
  },
  {
    name: "위 길게",
    cells: [
      [0, 0, 12, 6],
      [0, 6, 6, 12],
      [6, 6, 12, 12],
    ],
  },
  {
    name: "왼쪽 좁게",
    cells: [
      [0, 0, 4, 12],
      [4, 0, 12, 6],
      [4, 6, 12, 12],
    ],
  },
];

export function WindowPinPage({ onBack }: WindowPinPageProps) {
  const [board, setBoard] = useState<PinBoard | null>(null);
  const [readNote, setReadNote] = useState("");
  const [notice, setNotice] = useState("");
  const [busy, setBusy] = useState(false);
  const [picked, setPicked] = useState<string | null>(null);
  const [areaKind, setAreaKind] = useState(0);
  const [areaCell, setAreaCell] = useState<number | null>(null);
  const [hoverCell, setHoverCell] = useState<number | null>(null);
  const [dragging, setDragging] = useState<string | null>(null);
  const working = useRef(false);

  const load = useCallback(async () => {
    if (!desktopShell()) {
      setReadNote("런처 앱에서만 창 목록을 읽습니다.");
      return;
    }
    try {
      const next = await listPinWindows();
      setBoard(next);
      setPicked((current) => (current && next.rows.some((row) => row.id === current) ? current : null));
      setReadNote("");
      try {
        await placePinWords();
      } catch {
        // 글자를 두지 못해도 목록으로 고를 수 있다.
      }
    } catch (error) {
      setBoard(null);
      setReadNote(asMessage(error, "창 목록을 읽지 못했습니다."));
      try {
        await clearPinWords();
      } catch {
        // 목록 읽기에 실패했을 때 글자가 남아 있지 않게 한다.
      }
    }
  }, []);

  useEffect(() => {
    // 창을 바꾸는 중에 읽으면 바꾸기 전 상태가 섞일 수 있어, 끝난 뒤의 읽기에 맡긴다.
    const reload = () => {
      if (!working.current) {
        void load();
      }
    };
    reload();
    window.addEventListener("focus", reload);
    let stop = false;
    const unlistens: Array<() => void> = [];
    const keep = (done: () => void) => {
      if (stop) {
        done();
      } else {
        unlistens.push(done);
      }
    };
    if (desktopShell()) {
      void listen<string>("pin-words-changed", (event) => {
        void load().then(() => {
          setNotice(event.payload);
        });
      }).then(keep);
      void listen("panel-shown", () => {
        void load();
      }).then(keep);
    }
    return () => {
      stop = true;
      unlistens.forEach((done) => done());
      window.removeEventListener("focus", reload);
      if (desktopShell()) {
        void clearPinWords();
      }
    };
  }, [load]);

  const act = async (work: () => Promise<void>) => {
    working.current = true;
    setBusy(true);
    setNotice("");
    try {
      await work();
    } catch (error) {
      setNotice(asMessage(error, "창을 바꾸지 못했습니다."));
    } finally {
      await load();
      working.current = false;
      setBusy(false);
    }
  };

  const rows = board?.rows ?? [];

  return (
    <div className="flex h-full min-h-0 flex-col bg-paper">
      <header className="flex items-center gap-2 px-3 pt-3">
        <button type="button" className="icon-btn" onClick={onBack} aria-label="뒤로">
          <ArrowLeft className="h-4 w-4" />
        </button>
        <h1 className="min-w-0 flex-1 text-[15px] font-semibold text-desk">맨 앞에 두기</h1>
        <button
          type="button"
          className={HEAD_BUTTON}
          disabled={busy}
          onClick={() => {
            setNotice("");
            void load();
          }}
        >
          새로 고침
        </button>
        <button
          type="button"
          className={HEAD_BUTTON}
          disabled={busy || !board?.holding}
          onClick={() => void act(releaseWindowPins)}
        >
          모두 해제
        </button>
      </header>
      <div className="flex min-h-0 flex-1 flex-col">
        <div className="shrink-0 space-y-3 px-3 pt-3">
          <p className="text-xs leading-5 text-quiet">
            이름을 누르면 크기는 그대로 두고 그 창 전체를 앞에 표시합니다. 칸을 누르면 앞에 둔 창만 채우고, 목록을 끌어
            놓으면 그 창이 칸을 채웁니다.
          </p>
          <div className="flex flex-wrap gap-1">
            {AREAS.map((area, kind) => (
              <button
                key={area.name}
                type="button"
                className={
                  kind === areaKind
                    ? "rounded-full bg-ink-soft px-2 py-1 text-[11px] font-medium text-ink"
                    : "rounded-full px-2 py-1 text-[11px] text-quiet hover:bg-ink-soft/60"
                }
                onClick={() => {
                  setAreaKind(kind);
                  setAreaCell(null);
                  setHoverCell(null);
                }}
              >
                {area.name}
              </button>
            ))}
          </div>
          <div
            className="relative aspect-[2/1] w-1/2 overflow-hidden rounded-lg border border-line bg-paper"
            onDragLeave={(event) => {
              const next = event.relatedTarget;
              if (!(next instanceof Node) || !event.currentTarget.contains(next)) {
                setHoverCell(null);
              }
            }}
          >
            {AREAS[areaKind].cells.map(([left, top, right, bottom], index) => {
              const lit = dragging ? hoverCell === index : areaCell === index;
              return (
                <button
                  key={`${areaKind}-${left}-${top}`}
                  type="button"
                  disabled={busy}
                  aria-label={`${AREAS[areaKind].name} ${index + 1}칸`}
                  className={
                    lit
                      ? "absolute border border-line bg-ink-soft disabled:opacity-40"
                      : "absolute border border-line bg-paper hover:bg-ink-soft/50 disabled:opacity-40"
                  }
                  style={{
                    left: `${(left / 12) * 100}%`,
                    top: `${(top / 12) * 100}%`,
                    width: `${((right - left) / 12) * 100}%`,
                    height: `${((bottom - top) / 12) * 100}%`,
                  }}
                  onDragOver={(event) => {
                    event.preventDefault();
                    event.dataTransfer.dropEffect = "move";
                    setHoverCell(index);
                  }}
                  onDrop={(event) => {
                    event.preventDefault();
                    const id = event.dataTransfer.getData("text/plain");
                    setDragging(null);
                    setHoverCell(null);
                    if (!id || busy) {
                      return;
                    }
                    setPicked(id);
                    setAreaCell(index);
                    void act(() => placePinArea(id, areaKind, index, true));
                  }}
                  onClick={() => {
                    const row = rows.find((item) => item.id === picked);
                    if (!row || row.state !== "ours") {
                      setNotice("앞에 둔 창을 고른 뒤 칸을 누르세요.");
                      return;
                    }
                    setAreaCell(index);
                    void act(() => placePinArea(row.id, areaKind, index, false));
                  }}
                />
              );
            })}
          </div>
        </div>
        <div className="min-h-0 flex-1 space-y-3 overflow-y-auto px-3 pb-3 pt-3">
        {notice ? <p className="text-sm text-desk">{notice}</p> : null}
        {readNote ? <p className="text-sm text-desk">{readNote}</p> : null}
        {board && rows.length === 0 ? <p className="text-sm text-desk">앞에 둘 창이 없습니다.</p> : null}
        {rows.length > 0 ? (
          <ul className="card-surface divide-y divide-line/70">
            {rows.map((row) => (
              <li
                key={row.id}
                draggable={!busy}
                onDragStart={(event) => {
                  if ((event.target as HTMLElement).closest("[data-pin]")) {
                    event.preventDefault();
                    return;
                  }
                  event.dataTransfer.setData("text/plain", row.id);
                  event.dataTransfer.effectAllowed = "move";
                  setDragging(row.id);
                  setHoverCell(null);
                }}
                onDragEnd={() => {
                  setDragging(null);
                  setHoverCell(null);
                }}
                className={`flex items-center gap-2 px-3 py-2 ${picked === row.id ? "bg-ink-soft" : ""}`}
              >
                {row.iconImage ? (
                  <img src={row.iconImage} alt="" className="h-5 w-5 shrink-0" />
                ) : (
                  <AppWindow className="h-5 w-5 shrink-0 text-quiet" aria-hidden="true" />
                )}
                <div
                  role="button"
                  tabIndex={busy ? -1 : 0}
                  className={`min-w-0 flex-1 text-left ${busy ? "opacity-40" : ""}`}
                  aria-label={`${row.title} 앞으로 가져오기`}
                  aria-disabled={busy}
                  onClick={() => {
                    if (busy) {
                      return;
                    }
                    setPicked(row.id);
                    void act(() => revealPinWindow(row.id));
                  }}
                  onKeyDown={(event) => {
                    if (busy || (event.key !== "Enter" && event.key !== " ")) {
                      return;
                    }
                    event.preventDefault();
                    setPicked(row.id);
                    void act(() => revealPinWindow(row.id));
                  }}
                >
                  <p className="truncate text-sm font-medium text-desk" title={row.title}>
                    {row.title}
                  </p>
                  <p className="truncate text-[11px] text-quiet">
                    {row.app}
                    {STATE_NOTE[row.state] ? ` · ${STATE_NOTE[row.state]}` : ""}
                  </p>
                </div>
                <button
                  type="button"
                  className={
                    row.state === "free"
                      ? "shrink-0 rounded-full px-2.5 py-1 text-xs font-medium text-ink hover:bg-ink-soft disabled:opacity-40"
                      : "shrink-0 rounded-full bg-ink-soft px-2.5 py-1 text-xs font-medium text-ink disabled:opacity-40"
                  }
                  data-pin=""
                  disabled={busy}
                  aria-label={`${row.title} ${row.state === "free" ? "앞에 두기" : "해제"}`}
                  onClick={() => void act(() => setWindowPin(row.id, row.state === "free"))}
                >
                  {row.state === "free" ? "앞에 두기" : "해제"}
                </button>
              </li>
            ))}
          </ul>
        ) : null}
        </div>
      </div>
    </div>
  );
}

function asMessage(error: unknown, fallback: string): string {
  if (typeof error === "string" && error.trim()) {
    return error;
  }
  if (error instanceof Error && error.message.trim()) {
    return error.message;
  }
  return fallback;
}
