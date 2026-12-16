/** 홈 머리 단추 그림. 직접 그린 도형이며 글꼴·그림 파일을 쓰지 않는다. */

/** PC잠금: 머리와 이. 색은 스킨 글자색과 제목색을 따른다. */
export function KeyIcon() {
  return (
    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" aria-hidden="true" className="shrink-0">
      <circle cx="7" cy="12" r="3.5" fill="var(--home-title-ai)" />
      <path d="M10.4 12H20.2M16.6 12.2V15.4M19.4 12.2V14.6" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round" />
    </svg>
  );
}

/** 설정: 손잡이가 달린 두 줄. */
export function TuneIcon() {
  return (
    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" aria-hidden="true" className="shrink-0">
      <path d="M4 7.5h16M4 16.5h16" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round" />
      <circle cx="15" cy="7.5" r="3.4" fill="var(--home-title-ai)" />
      <circle cx="9" cy="16.5" r="3.4" fill="var(--home-title-name)" />
    </svg>
  );
}

/** 추가: 굵은 십자와 작은 점. */
export function PlusSparkIcon() {
  return (
    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" aria-hidden="true" className="shrink-0">
      <path d="M11 6v14M4 13h14" stroke="currentColor" strokeWidth="3.2" strokeLinecap="round" />
      <circle cx="19.5" cy="4.5" r="2.6" fill="#ffb020" />
    </svg>
  );
}
