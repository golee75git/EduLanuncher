import type { LucideIcon } from "lucide-react";
import type { HTMLAttributes, ReactNode } from "react";

interface SectionHeaderProps {
  title: string;
  meta?: string;
  trailing?: ReactNode;
  dot?: string;
  icon?: LucideIcon;
  /** 순서·감추기 단추. 있으면 제목 뒤에 trailing(동작), 맨 뒤에 이 단추를 둔다. */
  marks?: ReactNode;
  handle?: HTMLAttributes<HTMLDivElement>;
}

export function SectionHeader({ title, meta, trailing, dot, icon: Icon, marks, handle }: SectionHeaderProps) {
  return (
    <div className="sz-head mb-2 flex items-center gap-1" {...handle}>
      {dot ? <span className="home-dot" style={{ background: dot }} aria-hidden="true" /> : null}
      <h2 className="sz-name min-w-0 flex-1 truncate text-[15px] font-bold text-desk">
        {Icon ? <Icon className="sz-icon" aria-hidden="true" /> : null}
        {title}
      </h2>
      {meta ? <span className="shrink-0 text-[11px] text-quiet">{meta}</span> : null}
      {marks !== undefined ? (
        <span className="sz-acts">
          <span className="sz-do">{trailing}</span>
          <span className="sz-mk">{marks}</span>
        </span>
      ) : trailing ? (
        <span className="sz-acts">{trailing}</span>
      ) : null}
    </div>
  );
}
