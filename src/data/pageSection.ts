/** 하위 화면이 홈의 어느 아이콘에서 이어진 것인지. 색을 정할 때만 쓴다. */
export type PageSection = "url" | "app" | "folder" | "shortcuts" | "computer" | "work" | "notice";

const BY_VIEW: Record<string, PageSection> = {
  "pc-urls": "url",
  "site-sheet": "url",
  received: "folder",
  "pc-folder-find": "folder",
  "doc-search": "folder",
  shortcuts: "shortcuts",
  "computer-tools": "computer",
  troubleshoot: "computer",
  "troubleshoot-card": "computer",
  "pc-address": "computer",
  "pc-link": "computer",
  "pc-print": "computer",
  "pc-security": "computer",
  "privacy-scan": "computer",
  "window-pin": "computer",
  settings: "notice",
  notices: "notice",
  "notice-item": "notice",
  "notice-edit": "notice",
  "share-edit": "notice",
};

const BY_TYPE: Record<string, PageSection> = { url: "url", app: "app", file: "folder", folder: "folder", internal: "work" };

/** 홈은 undefined. 그 밖에 따로 적지 않은 화면은 업무도구 색을 쓴다. */
export function pageSection(view: { name: string; groupType?: string; createType?: string; tool?: { type: string }; id?: string }): PageSection | undefined {
  if (view.name === "home") {
    return undefined;
  }
  if (view.name === "tool-group" || view.name === "tool-edit") {
    return BY_TYPE[view.groupType ?? view.tool?.type ?? view.createType ?? ""] ?? "work";
  }
  if (view.name === "internal" && view.id?.startsWith("pc-sys:")) {
    return "computer";
  }
  return BY_VIEW[view.name] ?? "work";
}
