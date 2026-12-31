import { FolderOpen } from "lucide-react";
import { HighlightText } from "./HighlightText";
import type { DocHit } from "../services/documentSearchService";
import type { DocIndex } from "./useDocIndex";

interface DocHitCardProps {
  hit: DocHit;
  query: string;
  /** 한 파일에서 보여 줄 문장 수. 홈은 1, 더 보기는 2. */
  snippets: number;
  selected?: boolean;
  onOpen: () => void;
  onFolder: () => void;
}

export function DocHitCard({ hit, query, snippets, selected, onOpen, onFolder }: DocHitCardProps) {
  const shown = hit.snippets.slice(0, snippets);
  return (
    <div
      className={`card-surface relative cursor-pointer px-2.5 py-2 hover:border-ink/40 ${
        selected ? "ring-2 ring-inset ring-ink/40" : ""
      }`}
    >
      <div className="flex items-center gap-2">
        <span className="shrink-0 rounded bg-ink-soft px-1.5 py-px text-[10px] font-bold uppercase text-desk">
          {hit.ext}
        </span>
        <button
          type="button"
          title={hit.name}
          onClick={onOpen}
          className="min-w-0 flex-1 truncate text-left text-[13px] font-semibold text-desk after:absolute after:inset-0 after:content-['']"
        >
          <HighlightText text={hit.name} query={query} loose />
        </button>
        <button
          type="button"
          title={hit.place}
          aria-label="폴더 열기"
          onClick={onFolder}
          className="relative z-10 flex max-w-[42%] shrink-0 items-center gap-1 text-[11px] text-quiet hover:text-ink"
        >
          <span className="truncate">{hit.place}</span>
          <FolderOpen className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
        </button>
      </div>
      {hit.note ? (
        <p className="mt-1 text-xs leading-5 text-quiet">{hit.note}</p>
      ) : (
        shown.map((snippet, index) => (
          <p key={index} className="mt-1 text-xs leading-5 text-quiet">
            <HighlightText text={snippet} query={query} loose />
          </p>
        ))
      )}
      {hit.count > 1 ? <p className="text-xs leading-5 text-quiet">이 문서에서 {hit.count}곳</p> : null}
    </div>
  );
}

function indexedLabel(seconds: number): string {
  if (!seconds) {
    return "아직 색인하지 않았습니다.";
  }
  const when = new Date(seconds * 1000);
  const day =
    when.toDateString() === new Date().toDateString() ? "오늘" : `${when.getMonth() + 1}월 ${when.getDate()}일`;
  const time = `${String(when.getHours()).padStart(2, "0")}:${String(when.getMinutes()).padStart(2, "0")}`;
  return `마지막 색인: ${day} ${time}`;
}

/** 문서 결과가 없을 때: 처음이면 찾을 곳을 정하게 하고, 아니면 다시 찾는 방법을 알려 준다. */
export function DocEmpty({ index, hint, onSetup }: { index: DocIndex; hint: string; onSetup: () => void }) {
  const overview = index.overview;
  if (!overview) {
    return <p className="text-sm text-quiet">{hint || "내용이 일치하는 문서가 없습니다."}</p>;
  }
  if (overview.locked) {
    return <p className="text-sm text-quiet">관리자가 문서 색인을 막아 두었습니다.</p>;
  }
  if (!index.configured) {
    return (
      <div className="card-surface space-y-2 p-3">
        <p className="text-xs leading-5 text-quiet">
          문서 속 내용까지 찾으려면 찾을 곳을 정해 주세요. 고른 곳만 읽습니다.
        </p>
        <button type="button" className="btn-primary w-auto px-3" onClick={onSetup}>
          찾을 곳 정하기
        </button>
      </div>
    );
  }
  return (
    <div className="space-y-1 text-xs leading-5 text-quiet">
      <p className="text-sm">그 문장이 들어 있는 문서를 찾지 못했습니다.</p>
      {hint ? <p>{hint}</p> : null}
      <p>· 더 짧은 단어로 찾아 보세요.</p>
      <p>· HWP, 그림으로 된 PDF, 암호 파일은 내용을 읽지 못합니다.</p>
      <p className="flex flex-wrap items-center gap-2">
        <span>· {indexedLabel(overview.indexedAt)}</span>
        <button
          type="button"
          className="btn-secondary h-8 w-auto px-3 text-xs"
          disabled={index.running}
          onClick={index.start}
        >
          {index.running ? "색인 중..." : "지금 색인"}
        </button>
      </p>
      {index.message ? <p className="text-desk">{index.message}</p> : null}
    </div>
  );
}
