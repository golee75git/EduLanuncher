import { invoke } from "@tauri-apps/api/core";

export interface ReferenceRow {
  title: string;
  summary: string;
  url: string;
}

export function probeReferenceSite(address: string): Promise<{ host: string; tool: string | null }> {
  return invoke("probe_reference_site", { address });
}

/** 5초 안에 답이 없으면 실패로 본다. */
export function searchReferenceSite(host: string, tool: string, query: string): Promise<ReferenceRow[]> {
  return new Promise((resolve, reject) => {
    const timer = window.setTimeout(() => reject(new Error("시간 초과")), 5_000);
    invoke<ReferenceRow[]>("search_reference_site", { host, tool, query })
      .then(resolve, reject)
      .finally(() => window.clearTimeout(timer));
  });
}
