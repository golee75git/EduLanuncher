import type { ReferenceSite } from "../types/referenceSite";

export const REFERENCE_SITE_LIMIT = 10;
export const REFERENCE_NAME_LIMIT = 30;

const URL_LIMIT = 2048;
const HOST = /^[\p{L}\p{N}-]+(\.[\p{L}\p{N}-]+)+$/u;

function sameHost(address: string, host: string): boolean {
  return address.length <= URL_LIMIT && address.toLowerCase().startsWith(`https://${host}/`);
}

export function outboundUrl(site: ReferenceSite, query: string): string {
  if (site.kind === "site" && site.template) {
    const word = encodeURIComponent(query.trim());
    return site.template.replace("{q}", () => word);
  }
  return `https://www.google.com/search?q=${encodeURIComponent(`site:${site.host} ${query.trim()}`)}`;
}

/** 입력을 멈추면 결과 창을 열 주소. 검색란이 있는 첫 사이트만 연다. */
export function autoWindowUrl(sites: ReferenceSite[], query: string): string | null {
  const word = query.trim();
  if (word.length < 2 || word.length > 80 || queryHeld(word)) {
    return null;
  }
  const site = sites.find((entry) => entry.kind === "site");
  return site ? outboundUrl(site, word) : null;
}

/** 끌어 온 제목을 이름으로 쓰고, 없거나 주소 모양이면 호스트를 쓴다. */
export function referenceName(title: string | undefined, host: string): string {
  const text = (title ?? "").replace(/[\u0000-\u001f\u007f]/g, " ").trim();
  const name = text && !/^https?:\/\//i.test(text) ? text : host.replace(/^www\./, "");
  return name.slice(0, REFERENCE_NAME_LIMIT).trim();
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
    const path = typeof item.path === "string" && /^\/[\w./-]{1,199}$/.test(item.path) ? item.path : "/mcp";
    return typeof tool === "string" && /^search[\w-]{0,74}$/.test(tool) ? { id, name, host, kind, tool, path } : null;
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
