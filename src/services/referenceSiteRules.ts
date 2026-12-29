import type { ReferenceSite } from "../types/referenceSite";

export const REFERENCE_SITE_LIMIT = 10;
export const REFERENCE_NAME_LIMIT = 30;
export const REFERENCE_PROBE_WORD = "학교";

const URL_LIMIT = 2048;
const HOST = /^[\p{L}\p{N}-]+(\.[\p{L}\p{N}-]+)+$/u;
const PROBE_MARK = /%ED%95%99%EA%B5%90|학교/i;

function sameHost(address: string, host: string): boolean {
  return address.length <= URL_LIMIT && address.toLowerCase().startsWith(`https://${host}/`);
}

/** 사이트에서 '학교'를 검색한 결과 주소를 검색어 자리({q})가 있는 주소로 바꾼다. 못 바꾸면 null. */
export function templateFromResult(address: string, host: string): string | null {
  const text = address.trim();
  if (!sameHost(text, host) || !PROBE_MARK.test(text)) {
    return null;
  }
  return text.replace(PROBE_MARK, "{q}");
}

export function outboundUrl(site: ReferenceSite, query: string): string {
  if (site.kind === "site" && site.template) {
    const word = encodeURIComponent(query.trim());
    return site.template.replace("{q}", () => word);
  }
  return `https://www.google.com/search?q=${encodeURIComponent(`site:${site.host} ${query.trim()}`)}`;
}

/** 이메일이나 긴 번호가 든 검색어는 밖으로 보내지 않는다. */
export function queryHeld(query: string): boolean {
  return query.replace(/\D/g, "").length >= 11 || /[^\s@]+@[^\s@]+\.[^\s@]+/.test(query);
}

function asSite(value: unknown): ReferenceSite | null {
  const item = value as Partial<ReferenceSite> | null;
  if (!item || typeof item.id !== "string" || !item.id || typeof item.name !== "string") {
    return null;
  }
  const name = item.name.trim().slice(0, REFERENCE_NAME_LIMIT);
  const { id, host, kind, tool, template } = item;
  if (!name || typeof host !== "string" || !HOST.test(host)) {
    return null;
  }
  if (kind === "app") {
    return typeof tool === "string" && /^search[\w-]{0,74}$/.test(tool) ? { id, name, host, kind, tool } : null;
  }
  if (kind === "site") {
    return typeof template === "string" && template.includes("{q}") && sameHost(template, host)
      ? { id, name, host, kind, template }
      : null;
  }
  return kind === "google" ? { id, name, host, kind } : null;
}

export function asReferenceSites(value: unknown): ReferenceSite[] {
  if (!Array.isArray(value)) {
    return [];
  }
  const kept = new Map<string, ReferenceSite>();
  for (const entry of value) {
    const site = asSite(entry);
    if (site && !kept.has(site.id)) {
      kept.set(site.id, site);
    }
  }
  return [...kept.values()].slice(0, REFERENCE_SITE_LIMIT);
}
