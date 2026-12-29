import { invoke } from "@tauri-apps/api/core";
import { launchQuickUrl } from "./launcherService";

export interface ReferenceRow {
  title: string;
  summary: string;
  url: string;
}

export function probeReferenceSite(address: string): Promise<{ host: string; tool: string | null; path: string | null; template: string | null }> {
  return invoke("probe_reference_site", { address });
}

/** 결과 창을 열고, 못 열면 기본 브라우저로 연다. */
export function openSiteWindow(url: string): void {
  void invoke("open_site_window", { url }).catch(() => launchQuickUrl(url).catch(() => undefined));
}

/** 8초 안에 답이 없으면 실패로 본다. 세션이 필요한 서버는 두 번 오간다. */
export function searchReferenceSite(host: string, path: string, tool: string, query: string): Promise<ReferenceRow[]> {
  return new Promise((resolve, reject) => {
    const timer = window.setTimeout(() => reject(new Error("시간 초과")), 8_000);
    invoke<ReferenceRow[]>("search_reference_site", { host, path, tool, query })
      .then(resolve, reject)
      .finally(() => window.clearTimeout(timer));
  });
}
