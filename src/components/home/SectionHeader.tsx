import type { LucideIcon } from "lucide-react";
import type { ReactNode } from "react";

interface SectionHeaderProps {
  title: string;
  meta?: string;
  trailing?: ReactNode;
  dot?: string;
  icon?: LucideIcon;
}

export function SectionHeader({ title, meta, trailing, dot, icon: Icon }: SectionHeaderProps) {
  return (
    <div className="sz-head mb-2 flex items-center gap-1">
      {dot ? <span className="home-dot" style={{ background: dot }} aria-hidden="true" /> : null}
      <h2 className="sz-name min-w-0 flex-1 truncate text-[15px] font-bold text-desk">
        {Icon ? <Icon className="sz-icon" aria-hidden="true" /> : null}
        {title}
      </h2>
      {meta ? <span className="shrink-0 text-[11px] text-quiet">{meta}</span> : null}
      {trailing ? <span className="sz-acts">{trailing}</span> : null}
    </div>
  );
}
