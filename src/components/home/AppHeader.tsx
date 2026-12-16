import type { ReactNode } from "react";
import markUrl from "../../assets/home-mark.png";
import { KeyIcon, PlusSparkIcon, TuneIcon } from "./HeaderIcons";
import { SkinPicker } from "./SkinPicker";

interface AppHeaderProps {
  dateLabel: string;
  extra?: ReactNode;
  onLock: () => void;
  onSettings: () => void;
  onAdd: () => void;
}

export function AppHeader({ dateLabel, extra, onLock, onSettings, onAdd }: AppHeaderProps) {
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
          className="hd-b hd-lock"
          onClick={onLock}
          aria-label="PC잠금"
          title="PC잠금"
        >
          <KeyIcon />
          <span className="max-[519px]:hidden">PC잠금</span>
        </button>
        <button
          type="button"
          className="hd-b hd-set"
          onClick={onSettings}
          aria-label="설정"
          title="설정"
        >
          <TuneIcon />
          <span className="max-[519px]:hidden">설정</span>
        </button>
        <SkinPicker />
        <button
          type="button"
          className="hd-b hd-add"
          onClick={onAdd}
          aria-label="추가"
          title="추가"
        >
          <PlusSparkIcon />
          <span className="max-[519px]:hidden">추가</span>
        </button>
      </div>
    </header>
  );
}
