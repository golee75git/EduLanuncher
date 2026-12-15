import { Check } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { useSettingsStore } from "../../stores/settingsStore";
import { PANEL_SKIN_OPTIONS, type PanelSkin } from "../../types/settings";

interface SkinFace {
  paper: string;
  band: string;
  card: string;
  ink: string;
  ai: string;
  name: string;
  tiles: [string, string, string, string];
}

/**
 * 작은 그림에 쓰는 색. 스킨 색은 html[data-skin]에만 걸려 있어 여기 따로 둔다.
 * index.css·skins.css의 색을 바꾸면 함께 고친다.
 * 카드형 홈 배치는 색이 아니라 배치라서 설정에서만 고른다.
 */
const FACES: Partial<Record<PanelSkin, SkinFace>> = {
  paper: { paper: "#eef1f3", band: "#eef1f3", card: "#ffffff", ink: "#146b5e", ai: "#0f9a70", name: "#0f5147", tiles: ["#146b5e", "#146b5e", "#146b5e", "#146b5e"] },
  bright: { paper: "#f7f2e9", band: "#f7f2e9", card: "#fffcf7", ink: "#7a4528", ai: "#b4561a", name: "#5c321c", tiles: ["#7a4528", "#7a4528", "#7a4528", "#7a4528"] },
  dusk: { paper: "#1b2321", band: "#1b2321", card: "#262f2c", ink: "#5aa390", ai: "#88efc5", name: "#b4e3d4", tiles: ["#5aa390", "#5aa390", "#5aa390", "#5aa390"] },
  teal: { paper: "#f5f7f8", band: "#e7f2f0", card: "#ffffff", ink: "#0e7c6b", ai: "#0f9a70", name: "#0b5568", tiles: ["#2b59c3", "#b4234a", "#1f7a45", "#8a5a00"] },
  "teal-dark": { paper: "#111416", band: "#102927", card: "#1b1f22", ink: "#0e7c6b", ai: "#88efc5", name: "#bfe6f2", tiles: ["#8aa4de", "#d6869b", "#84b699", "#bfa473"] },
  "folder-tab": { paper: "#e9edf3", band: "#e9edf3", card: "#ffffff", ink: "#27407a", ai: "#2a5ab5", name: "#1b2e5c", tiles: ["#2a5ab5", "#6b43ad", "#a9501f", "#24734a"] },
  "grid-note": { paper: "#fbfdfc", band: "#fbfdfc", card: "#ffffff", ink: "#1e56d6", ai: "#c2412d", name: "#16439f", tiles: ["#ffe36e", "#bfe8ff", "#ffd0c2", "#c9f0b8"] },
  timetable: { paper: "#ffffff", band: "#ffffff", card: "#eef0f4", ink: "#2b2f38", ai: "#7643c0", name: "#2f5fc8", tiles: ["#2f5fc8", "#7643c0", "#b5521d", "#16785a"] },
  window: { paper: "#dde8ee", band: "#f3efe2", card: "#ffffff", ink: "#256080", ai: "#a5602d", name: "#1a4a64", tiles: ["#2f6f8f", "#6b5fa8", "#a5602d", "#377459"] },
  chalk: { paper: "#1f3b37", band: "#1f3b37", card: "#2a4641", ink: "#f2d675", ai: "#f2d675", name: "#b6e6a8", tiles: ["#9fd4ff", "#d9c2ff", "#ffc19c", "#b6e6a8"] },
};

const SHORT_LABEL: Partial<Record<PanelSkin, string>> = { "teal-dark": "청록 어둡게" };

function SkinThumb({ face }: { face: SkinFace }) {
  return (
    <span className="block overflow-hidden rounded-md" style={{ background: face.paper }} aria-hidden="true">
      <span className="block px-1.5 pb-1 pt-1.5" style={{ background: face.band }}>
        <span className="block text-[9px] font-extrabold leading-none">
          <span style={{ color: face.ai }}>AI</span>
          <span style={{ color: face.name }}>런처</span>
        </span>
        <span className="mt-1 block h-2 rounded-full" style={{ background: face.card }} />
      </span>
      <span className="grid grid-cols-4 gap-1 px-1.5 pt-1.5">
        {face.tiles.map((color, at) => (
          <span key={at} className="h-2.5 rounded-[3px]" style={{ background: color }} />
        ))}
      </span>
      <span className="mx-1.5 mb-1.5 mt-1.5 flex items-center justify-between rounded-[3px] p-1" style={{ background: face.card }}>
        <span className="h-1 w-6 rounded-full opacity-40" style={{ background: face.name }} />
        <span className="h-2 w-3.5 rounded-[3px]" style={{ background: face.ink }} />
      </span>
    </span>
  );
}

/** 색 견본 세 장을 펼친 그림. 직접 그린 도형이며 스킨과 상관없이 같은 색이다. */
function FanIcon() {
  return (
    <svg width="17" height="17" viewBox="0 0 24 24" aria-hidden="true" className="shrink-0">
      {[
        [-38, "#2f6fe4"],
        [0, "#12a67c"],
        [38, "#ff8a3d"],
      ].map(([angle, color]) => (
        <rect key={color} x="8.6" y="2.6" width="6.8" height="17.4" rx="2.4" fill={String(color)} stroke="#fff" strokeWidth="0.9" transform={`rotate(${angle} 12 18.4)`} />
      ))}
      <circle cx="12" cy="18.4" r="1.5" fill="#fff" />
    </svg>
  );
}

export function SkinPicker() {
  const skin = useSettingsStore((state) => state.settings.panelSkin);
  const update = useSettingsStore((state) => state.update);
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) {
      return;
    }
    const onPointer = (event: PointerEvent) => {
      if (!rootRef.current?.contains(event.target as Node)) {
        setOpen(false);
      }
    };
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        setOpen(false);
      }
    };
    window.addEventListener("pointerdown", onPointer);
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("pointerdown", onPointer);
      window.removeEventListener("keydown", onKey);
    };
  }, [open]);

  return (
    <div ref={rootRef}>
      <button
        type="button"
        className="hd-b hd-skin"
        onClick={() => setOpen((value) => !value)}
        aria-expanded={open}
        aria-label="스킨"
        title="스킨"
      >
        <FanIcon />
        <span className="max-[519px]:hidden">스킨</span>
      </button>
      {open ? (
        <div className="absolute left-4 right-4 top-[64px] z-40 rounded-xl border border-line bg-card p-3 shadow-pop" role="group" aria-label="화면 스킨 고르기">
          <div className="grid grid-cols-[repeat(auto-fill,minmax(80px,1fr))] gap-2">
            {PANEL_SKIN_OPTIONS.map((item) => {
              const face = FACES[item.id];
              if (!face) {
                return null;
              }
              const chosen = skin === item.id;
              return (
                <button
                  key={item.id}
                  type="button"
                  className={`rounded-lg border-2 p-0.5 text-center transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ink ${chosen ? "border-ink" : "border-transparent hover:border-line"}`}
                  onClick={() => void update({ panelSkin: item.id })}
                  aria-pressed={chosen}
                  title={item.hint || item.label}
                >
                  <SkinThumb face={face} />
                  <span className="mt-1 flex items-center justify-center gap-0.5 whitespace-nowrap text-[10px] font-medium text-desk">
                    {chosen ? <Check className="h-3 w-3 shrink-0" aria-hidden="true" /> : null}
                    {SHORT_LABEL[item.id] ?? item.label}
                  </span>
                </button>
              );
            })}
          </div>
          <p className="mt-2 text-[10px] text-quiet">누르면 바로 바뀝니다. 카드형 홈 배치는 설정에서 고릅니다.</p>
        </div>
      ) : null}
    </div>
  );
}
