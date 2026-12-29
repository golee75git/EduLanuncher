import { useEffect, useState } from "react";
import { loadOrgPolicy } from "../services/orgPolicy";

export type SiteDropChoice = "favorite" | "reference" | "both";

const CHOICES: Array<{ id: SiteDropChoice; title: string; text: string; tone: string }> = [
  { id: "favorite", title: "즐겨찾기 추가", text: "홈의 사이트 바로가기로 둡니다", tone: "drop-notice" },
  { id: "reference", title: "참고 사이트 추가", text: "검색할 때 이 사이트에서 먼저 찾습니다", tone: "drop-tools" },
  { id: "both", title: "둘 다 추가", text: "바로가기로 두고 참고 사이트로도 씁니다", tone: "drop-recent" },
];

/** 끌어 놓은 사이트를 어디에 넣을지 고르는 큰 단추. */
export function DropSiteChoices({ onChoose }: { onChoose: (choice: SiteDropChoice) => void }) {
  const [blocked, setBlocked] = useState(false);

  useEffect(() => {
    void loadOrgPolicy().then((policy) => setBlocked(policy.disableReferenceSites));
  }, []);

  return (
    <div className="space-y-2">
      {CHOICES.filter((choice) => !blocked || choice.id === "favorite").map((choice) => (
        <button
          key={choice.id}
          type="button"
          className={`btn-secondary ${choice.tone} flex min-h-[72px] w-full flex-col items-center justify-center gap-1 py-3`}
          onClick={() => onChoose(choice.id)}
        >
          <span className="text-lg font-bold leading-6">{choice.title}</span>
          <span className="text-xs font-normal leading-4">{choice.text}</span>
        </button>
      ))}
      {blocked ? null : (
        <p className="text-[11px] leading-4 text-quiet">
          참고 사이트로 넣으면 그 사이트에 접속해 검색 방법을 확인합니다. MCP 서버나 검색란이 있는 사이트에는 검색어를 입력하면 바로 전송됩니다.
        </p>
      )}
    </div>
  );
}
