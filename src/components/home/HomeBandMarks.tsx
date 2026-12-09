interface HomeBandMarksProps {
  label: string;
  upOff: boolean;
  downOff: boolean;
  onUp: () => void;
  onDown: () => void;
  onHide: () => void;
}

export function HomeBandMarks({ label, upOff, downOff, onUp, onDown, onHide }: HomeBandMarksProps) {
  return (
    <>
      <button
        type="button"
        className="icon-btn p-1 disabled:opacity-30"
        aria-label={`${label} 위로`}
        title={`${label} 위로`}
        disabled={upOff}
        onClick={onUp}
      >
        <BandTriangle dir="up" />
      </button>
      <button
        type="button"
        className="icon-btn p-1 disabled:opacity-30"
        aria-label={`${label} 아래로`}
        title={`${label} 아래로`}
        disabled={downOff}
        onClick={onDown}
      >
        <BandTriangle dir="down" />
      </button>
      <button
        type="button"
        className="rounded-full px-2 py-0.5 text-[11px] font-medium text-quiet transition-colors duration-150 hover:bg-ink-soft"
        onClick={onHide}
      >
        감추기
      </button>
    </>
  );
}

function BandTriangle({ dir }: { dir: "up" | "down" }) {
  const points = dir === "up" ? "5,1 9,7 1,7" : "1,1 9,1 5,7";
  return (
    <svg viewBox="0 0 10 8" className="h-2.5 w-2.5" aria-hidden="true">
      <polygon points={points} fill="currentColor" />
    </svg>
  );
}
