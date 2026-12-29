import { useState } from "react";
import { useSettingsStore } from "../stores/settingsStore";
import type { ReferenceSite } from "../types/referenceSite";

const KIND_LABEL: Record<ReferenceSite["kind"], string> = {
  app: "런처에 표시",
  site: "결과 창에 표시",
  google: "브라우저 · 구글 검색",
};

const SMALL = "shrink-0 rounded-md border border-line px-2 py-0.5 text-[12px] text-desk disabled:opacity-40";

/** 등록한 참고 사이트의 순서 변경과 삭제. 추가는 사이트를 끌어 놓아서 한다. */
export function ReferenceSiteManager() {
  const sites = useSettingsStore((state) => state.settings.referenceSites);
  const update = useSettingsStore((state) => state.update);
  const [open, setOpen] = useState(false);

  const save = (next: ReferenceSite[]) => void update({ referenceSites: next });

  const move = (index: number, step: number) => {
    const next = [...sites];
    [next[index], next[index + step]] = [next[index + step], next[index]];
    save(next);
  };

  return (
    <div className="px-2 py-1">
      <button type="button" className="text-[11px] text-quiet underline" aria-expanded={open} onClick={() => setOpen(!open)}>
        참고 사이트 관리 ({sites.length})
      </button>
      {open ? (
        <div className="mt-1 space-y-1">
          {sites.map((site, index) => (
            <div key={site.id} className="flex items-center gap-1.5">
              <span className="min-w-0 flex-1">
                <span className="block truncate text-[13px] text-desk">{site.name}</span>
                <span className="block truncate text-[11px] text-quiet">
                  {site.host} · {KIND_LABEL[site.kind]}
                </span>
              </span>
              <button type="button" className={SMALL} disabled={index === 0} onClick={() => move(index, -1)} aria-label={`${site.name} 위로`}>
                ▲
              </button>
              <button type="button" className={SMALL} disabled={index === sites.length - 1} onClick={() => move(index, 1)} aria-label={`${site.name} 아래로`}>
                ▼
              </button>
              <button type="button" className={SMALL} onClick={() => save(sites.filter((item) => item.id !== site.id))}>
                삭제
              </button>
            </div>
          ))}
          <p className="text-[11px] text-quiet">추가하려면 사이트를 런처에 끌어 놓습니다.</p>
        </div>
      ) : null}
    </div>
  );
}
