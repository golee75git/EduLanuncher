import { useEffect, useState } from "react";
import { launchQuickUrl } from "../services/launcherService";
import { loadOrgPolicy } from "../services/orgPolicy";
import { outboundUrl, queryHeld } from "../services/referenceSiteRules";
import { searchReferenceSite, type ReferenceRow } from "../services/referenceSiteService";
import { useSettingsStore } from "../stores/settingsStore";
import type { ReferenceSite } from "../types/referenceSite";

const ROW = "desk-row w-full text-left";

function open(url: string) {
  void launchQuickUrl(url).catch(() => undefined);
}

function SiteHits({ site, query }: { site: ReferenceSite; query: string }) {
  const [rows, setRows] = useState<ReferenceRow[] | "loading" | "failed">("loading");

  useEffect(() => {
    let alive = true;
    searchReferenceSite(site.host, site.tool ?? "", query).then(
      (found) => alive && setRows(found),
      () => alive && setRows("failed"),
    );
    return () => {
      alive = false;
    };
  }, [site.host, site.tool, query]);

  if (rows === "loading") {
    return <p className="px-2 py-1 text-[12px] text-quiet">찾는 중…</p>;
  }
  if (rows === "failed") {
    return (
      <button type="button" className={ROW} onClick={() => open(outboundUrl(site, query))}>
        불러오지 못함 · 브라우저로 찾기
      </button>
    );
  }
  if (rows.length === 0) {
    return <p className="px-2 py-1 text-[12px] text-quiet">결과가 없습니다.</p>;
  }
  return (
    <>
      {rows.map((row) => (
        <button key={row.url} type="button" className={ROW} onClick={() => open(row.url)} title={row.url}>
          <span className="min-w-0 flex-1">
            <span className="block truncate">{row.title}</span>
            <span className="block truncate text-[11px] text-quiet">{row.summary}</span>
          </span>
        </button>
      ))}
    </>
  );
}

interface ReferenceSiteResultsProps {
  query: string;
  /** Ctrl+Enter로 보낸 검색어 */
  asked: string;
  onAsk: (query: string) => void;
}

export function ReferenceSiteResults({ query, asked, onAsk }: ReferenceSiteResultsProps) {
  const sites = useSettingsStore((state) => state.settings.referenceSites);
  const [blocked, setBlocked] = useState(true);
  const word = query.trim();

  useEffect(() => {
    void loadOrgPolicy().then((policy) => setBlocked(policy.disableReferenceSites));
  }, []);

  if (blocked || sites.length === 0 || word.length < 2 || word.length > 80) {
    return null;
  }
  if (queryHeld(word)) {
    return <p className="px-2 py-1 text-[12px] text-quiet">이메일이나 긴 번호가 든 검색어는 참고 사이트로 보내지 않습니다.</p>;
  }
  if (asked !== word) {
    return (
      <button type="button" className={`${ROW} gap-2 font-semibold`} onClick={() => onAsk(word)}>
        참고 사이트에서 「{word}」 찾기 <span className="text-[11px] text-quiet">Ctrl+Enter</span>
      </button>
    );
  }
  return (
    <>
      {sites.map((site) => (
        <section key={site.id} aria-label={site.name}>
          <h2 className="px-2 pt-2 text-[12px] font-semibold text-quiet">{site.name}</h2>
          {site.kind === "app" ? (
            <SiteHits key={word} site={site} query={word} />
          ) : (
            <button type="button" className={ROW} onClick={() => open(outboundUrl(site, word))}>
              {site.name}에서 「{word}」 찾기 ↗
            </button>
          )}
        </section>
      ))}
    </>
  );
}
