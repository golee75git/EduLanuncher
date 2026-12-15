import { Plus, Settings } from "lucide-react";
import type { ReactNode } from "react";
import markUrl from "../../assets/home-mark.png";
import { SkinPicker } from "./SkinPicker";

interface AppHeaderProps {
  dateLabel: string;
  extra?: ReactNode;
  onSettings: () => void;
  onAdd: () => void;
}

export function AppHeader({ dateLabel, extra, onSettings, onAdd }: AppHeaderProps) {
  return (
    <header className="relative flex h-[82px] shrink-0 items-center justify-between gap-2 px-5">
      <div className="flex min-w-0 items-center gap-2.5">
        <img src={markUrl} alt="" width={38} height={38} className="h-[38px] w-[38px] shrink-0 rounded-[10px] object-cover" />
        <h1 className="truncate text-[21px] font-extrabold leading-tight tracking-tight">
          <span className="home-title-ai">AI</span>
          <span className="home-title-name">런처박스</span>
        </h1>
      </div>
      <div className="flex shrink-0 items-center gap-1.5">
        {extra}
        <span className="home-date text-[11px] max-[449px]:hidden">{dateLabel}</span>
        <button
          type="button"
          className="home-settings inline-flex h-8 min-w-8 items-center gap-1 rounded-lg bg-ink-soft px-2 text-[12px] font-medium text-desk transition-colors duration-150 hover:bg-ink-soft/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ink"
          onClick={onSettings}
          aria-label="설정"
          title="설정"
        >
          <Settings className="h-3.5 w-3.5" aria-hidden="true" />
          <span className="max-[519px]:hidden">설정</span>
        </button>
        <SkinPicker />
        <button
          type="button"
          className="inline-flex h-8 min-w-8 items-center gap-1 rounded-lg bg-ink px-2.5 text-[12px] font-medium text-white transition-colors duration-150 hover:bg-ink-strong focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ink"
          onClick={onAdd}
          aria-label="추가"
          title="추가"
        >
          <Plus className="h-3.5 w-3.5" aria-hidden="true" />
          <span className="max-[519px]:hidden">추가</span>
        </button>
      </div>
    </header>
  );
}
