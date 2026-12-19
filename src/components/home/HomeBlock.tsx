import type { ReactNode } from "react";
import { returnBlock } from "../../services/bandNoteService";
import { useSettingsStore } from "../../stores/settingsStore";
import { asHomeFloats, HOME_BLOCK_LABEL, type HomeBlockId } from "../../types/settings";
import { useBandDrag, useBlockDrag } from "./useBandDrag";

/** 띄운 칸이 비워 둔 자리. */
export function BlockSeat({ id, handle }: { id: HomeBlockId; handle?: object }) {
  return (
    <div className="band-seat" data-band={id}>
      <span {...handle}>{HOME_BLOCK_LABEL[id]} · 바탕화면에 있음</span>
      <button
        type="button"
        className="rounded-full px-2 py-0.5 text-[11px] font-medium text-ink transition-colors duration-150 hover:bg-ink-soft"
        onClick={() => returnBlock(id)}
      >
        집에가기
      </button>
    </div>
  );
}

/** 바로가기 아이콘·일정·결재·메모처럼 제목 줄만으로 잡기 어려운 칸은 통째로 끈다. */
export function HomeBlock({ id, children }: { id: "icons" | "todo" | "sign" | "memo"; children: ReactNode }) {
  const { handle } = useBandDrag();
  const floating = useSettingsStore((state) => asHomeFloats(state.settings.homeFloats).some((item) => item.id === id));
  const hidden = useSettingsStore((state) => id !== "memo" && state.settings.homeBlocksHidden.includes(id));
  const moving = useBlockDrag((state) => state.drag?.id === id);
  if (floating) {
    return (
      <div className="mx-auto w-full max-w-[600px] shrink-0 px-7 py-1">
        <BlockSeat id={id} />
      </div>
    );
  }
  if (hidden) {
    return null;
  }
  return (
    <div className={`band-whole shrink-0${moving ? " band-moving" : ""}`} {...handle(id)}>
      {children}
    </div>
  );
}

/** 끄는 동안 나오는 감추기 칸과 안내. */
export function BlockDragOverlay() {
  const drag = useBlockDrag((state) => state.drag);
  if (!drag) {
    return null;
  }
  return (
    <>
      {drag.outside ? <div className="band-banner">놓으면 바탕화면에 띄웁니다</div> : null}
      <div data-band-bin className={`band-bin${drag.overBin ? " over" : ""}`}>
        여기에 놓으면 감추기
      </div>
    </>
  );
}
