import type { PointerEvent as ReactPointerEvent, ReactNode, Ref } from "react";
import type { PreviewCorner } from "../services/previewFrame";

type RimPointer = ReactPointerEvent<HTMLDivElement>;

const CORNERS: PreviewCorner[] = ["nw", "ne", "sw", "se"];

const CORNER_PLACE: Record<PreviewCorner, string> = {
  nw: "left-0 top-0 cursor-nwse-resize",
  ne: "right-0 top-0 cursor-nesw-resize",
  sw: "left-0 bottom-0 cursor-nesw-resize",
  se: "right-0 bottom-0 cursor-nwse-resize",
};

/** 사진 칸의 아래 경계와 네 모서리. 캔버스 끌기와 겹치지 않게 칸 위에 둔다. */
export function PreviewFrameRim({
  frameRef,
  children,
  onEdgeDown,
  onEdgeMove,
  onEdgeUp,
  onCornerDown,
  onCornerMove,
  onCornerUp,
}: {
  frameRef: Ref<HTMLDivElement>;
  children: ReactNode;
  onEdgeDown: (event: RimPointer) => void;
  onEdgeMove: (event: RimPointer) => void;
  onEdgeUp: (event: RimPointer) => void;
  onCornerDown: (corner: PreviewCorner, event: RimPointer) => void;
  onCornerMove: (event: RimPointer) => void;
  onCornerUp: (event: RimPointer) => void;
}) {
  return (
    <div className="relative w-full min-w-0">
      <div ref={frameRef} className="w-full min-w-0 overflow-x-auto rounded-t-lg border border-b-0 border-line bg-card">
        {children}
      </div>
      <div
        role="separator"
        aria-orientation="horizontal"
        aria-label="미리보기 아래쪽"
        className="h-3 shrink-0 cursor-ns-resize touch-none rounded-b-lg border border-line bg-card"
        onPointerDown={onEdgeDown}
        onPointerMove={onEdgeMove}
        onPointerUp={onEdgeUp}
        onPointerCancel={onEdgeUp}
      />
      {CORNERS.map((corner) => (
        <div
          key={corner}
          role="separator"
          aria-label="미리보기 모서리"
          className={`absolute z-10 h-3 w-3 touch-none ${CORNER_PLACE[corner]}`}
          onPointerDown={(event) => onCornerDown(corner, event)}
          onPointerMove={onCornerMove}
          onPointerUp={onCornerUp}
          onPointerCancel={onCornerUp}
        />
      ))}
    </div>
  );
}
