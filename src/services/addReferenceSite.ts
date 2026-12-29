import { useSettingsStore } from "../stores/settingsStore";
import type { ReferenceSite } from "../types/referenceSite";
import { referenceName, REFERENCE_SITE_LIMIT } from "./referenceSiteRules";
import { probeReferenceSite } from "./referenceSiteService";

const KIND_NOTE: Record<ReferenceSite["kind"], string> = {
  app: "결과가 런처 안에 나옵니다.",
  site: "결과는 결과 창에 나옵니다.",
  google: "검색란을 찾지 못해 구글 검색으로 엽니다.",
};

/** 끌어 놓은 주소를 확인해 참고 사이트에 넣고, 알릴 문장을 돌려준다. */
export async function addReferenceSite(url: string, name?: string): Promise<string> {
  // 참고 사이트는 https 만 쓴다. http 로 끌어온 주소는 https 로 확인한다.
  const address = url.trim().replace(/^http:\/\//i, "https://");
  const { host, tool, path, template } = await probeReferenceSite(address);
  const sites = useSettingsStore.getState().settings.referenceSites;
  const existing = sites.find((site) => site.host === host);
  if (!existing && sites.length >= REFERENCE_SITE_LIMIT) {
    return `참고 사이트는 ${REFERENCE_SITE_LIMIT}개까지 넣을 수 있습니다.`;
  }
  const base = { id: existing?.id ?? crypto.randomUUID(), name: existing?.name ?? referenceName(name, host), host };
  const site: ReferenceSite = tool
    ? { ...base, kind: "app", tool, path: path ?? "/mcp" }
    : template
      ? { ...base, kind: "site", template }
      : { ...base, kind: "google" };
  // 같은 사이트를 다시 놓으면 자리를 지킨 채 검색 방법만 새로 확인한다.
  const next = existing ? sites.map((item) => (item.id === existing.id ? site : item)) : [...sites, site];
  await useSettingsStore.getState().update({ referenceSites: next });
  return `${existing ? "참고 사이트를 다시 확인했습니다." : "참고 사이트에 넣었습니다."} ${KIND_NOTE[site.kind]}`;
}
