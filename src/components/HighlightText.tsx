import { highlightLoose, highlightParts } from "../services/searchService";

interface HighlightTextProps {
  text: string;
  query: string;
  /** 참이면 띄어쓰기를 무시하고 맞는 곳을 모두 형광색으로 칠한다(문서 본문용). */
  loose?: boolean;
}

export function HighlightText({ text, query, loose = false }: HighlightTextProps) {
  const parts = loose ? highlightLoose(text, query) : highlightParts(text, query);
  const markClass = loose ? "rounded-sm bg-hit text-desk" : "rounded-sm bg-ink-soft font-semibold text-ink-strong";
  return (
    <>
      {parts.map((part, index) =>
        part.match ? (
          <mark key={`${part.text}-${index}`} className={markClass}>
            {part.text}
          </mark>
        ) : (
          <span key={`${part.text}-${index}`}>{part.text}</span>
        ),
      )}
    </>
  );
}
