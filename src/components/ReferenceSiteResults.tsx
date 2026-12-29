import { useEffect, useState } from "react";
import { launchQuickUrl } from "../services/launcherService";
import { loadOrgPolicy } from "../services/orgPolicy";
import { autoWindowUrl, outboundUrl, queryHeld } from "../services/referenceSiteRules";
import { openSiteWindow, searchReferenceSite, type ReferenceRow } from "../services/referenceSiteService";
import { useSettingsStore } from "../stores/settingsStore";
import { ReferenceSiteManager } from "./ReferenceSiteManager";
import type { ReferenceSite } from "../types/referenceSite";

const ROW = "desk-row w-full text-left";
/** 입력을 멈춘 뒤 MCP 사이트로 검색어를 보내기까지의 시간 */
const SEND_DELAY_MS = 1000;
/** 마지막으로 자동으로 연 주소. 창을 닫은 뒤 같은 검색어로 다시 뜨지 않게 한다. */
let autoOpened = "";

function open(url: string) {
  void launchQuickUrl(url).catch(() => undefined);
}

function SiteHits({ site, query }: { site: ReferenceSite; query: string }) {
  const [rows, setRows] = useState<ReferenceRow[] | "loading" | "failed">("loading");

  useEffect(() => {
    let alive = true;
    searchReferenceSite(site.host, site.path ?? "/mcp", site.tool ?? "", query).then(
      (found) => alive && setRows(found),
      () => alive && setRows("failed"),
    );
    return () => {
      alive = false;
    };
  }, [site.host, site.path, site.tool, query]);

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

export function ReferenceSiteResults({ query }: { query: string }) {
  const sites = useSettingsStore((state) => state.settings.referenceSites);
  const [blocked, setBlocked] = useState(true);
  const word = query.trim();
  const [sent, setSent] = useState("");

  useEffect(() => {
    void loadOrgPolicy().then((policy) => setBlocked(policy.disableReferenceSites));
  }, []);

  useEffect(() => {
    const timer = window.setTimeout(() => setSent(word), SEND_DELAY_MS);
    return () => window.clearTimeout(timer);
  }, [word]);

  useEffect(() => {
    const url = !blocked && sent === word ? autoWindowUrl(sites, sent) : null;
    if (url && url !== autoOpened) {
      autoOpened = url;
      openSiteWindow(url, true);
    }
  }, [blocked, sent, word, sites]);

  if (blocked || sites.length === 0 || word.length < 2 || word.length > 80) {
    return null;
  }
  if (queryHeld(word)) {
    return <p className="px-2 py-1 text-[12px] text-quiet">이메일이나 긴 번호가 든 검색어는 참고 사이트로 보내지 않습니다.</p>;
  }
  return (
    <>
      {sites.map((site) => (
        <section key={site.id} aria-label={site.name}>
          <h2 className="desk-label">참고 사이트 · {site.name}</h2>
          {site.kind === "app" ? (
            sent === word ? (
              <SiteHits key={word} site={site} query={word} />
            ) : (
              <p className="px-2 py-1 text-[12px] text-quiet">찾는 중…</p>
            )
          ) : site.kind === "site" ? (
            <div className="flex items-center gap-1">
              <button type="button" className={ROW} onClick={() => openSiteWindow(outboundUrl(site, word))}>
                {site.name}에서 「{word}」 결과 보기
              </button>
              <button type="button" className="shrink-0 px-2 text-[11px] text-quiet" onClick={() => open(outboundUrl(site, word))}>
                브라우저 ↗
              </button>
            </div>
          ) : (
            <button type="button" className={ROW} onClick={() => open(outboundUrl(site, word))}>
              {site.name}에서 「{word}」 찾기 ↗
            </button>
          )}
        </section>
      ))}
      <ReferenceSiteManager />
    </>
  );
}
