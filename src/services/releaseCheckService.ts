import { invoke } from "@tauri-apps/api/core";
import { APP_CONFIG } from "../config/app";

const RELEASE_API = "https://api.github.com/repos/golee75git/EduLanuncher/releases/latest";

export function parseReleaseParts(value: string): [number, number, number, number] {
  const match = /^(\d+)\.(\d+)\.(\d+)(?:-(\d+))?/.exec(value.trim());
  if (!match) {
    return [0, 0, 0, 0];
  }
  return [
    Number(match[1]),
    Number(match[2]),
    Number(match[3]),
    match[4] ? Number(match[4]) : 0,
  ];
}

export function isReleaseNewer(latest: string, current: string): boolean {
  const next = parseReleaseParts(latest);
  const now = parseReleaseParts(current);
  for (let index = 0; index < next.length; index += 1) {
    if (next[index] !== now[index]) {
      return next[index] > now[index];
    }
  }
  return false;
}

async function readTagFromSite(): Promise<string | null> {
  try {
    const response = await fetch(RELEASE_API, {
      headers: {
        Accept: "application/vnd.github+json",
      },
    });
    if (!response.ok) {
      return null;
    }
    const body: unknown = await response.json();
    if (!body || typeof body !== "object") {
      return null;
    }
    const tag = (body as { tag_name?: unknown }).tag_name;
    return typeof tag === "string" && tag.trim() ? tag.trim() : null;
  } catch {
    return null;
  }
}

export async function readLatestReleaseTag(): Promise<string | null> {
  try {
    const tag = await invoke<string>("latest_release_tag");
    if (typeof tag === "string" && tag.trim()) {
      return tag.trim();
    }
  } catch {
    // Command is unavailable in browser preview.
  }
  return readTagFromSite();
}

export interface ReleaseNote {
  tag: string;
  date: string;
  body: string;
}

const HISTORY_API = "https://api.github.com/repos/golee75git/EduLanuncher/releases?per_page=100";
/** 릴리스 글마다 붙는 같은 안내 문장은 내역에서 뺀다. */
const REPEATED_LINE = "이전에 설치한 런처는 새 설치 파일로 바꿔 설치해야 합니다.";

async function readHistoryFromSite(): Promise<ReleaseNote[]> {
  const response = await fetch(HISTORY_API, { headers: { Accept: "application/vnd.github+json" } });
  const body: unknown = response.ok ? await response.json() : null;
  if (!Array.isArray(body)) {
    return [];
  }
  return body.map((item: { tag_name?: unknown; published_at?: unknown; body?: unknown }) => ({
    tag: String(item?.tag_name ?? ""),
    date: String(item?.published_at ?? "").slice(0, 10),
    body: String(item?.body ?? "").slice(0, 4000),
  }));
}

/** 최신 버전이 앞. 가져오지 못하면 빈 목록. */
export async function readReleaseHistory(): Promise<ReleaseNote[]> {
  let rows: ReleaseNote[] = [];
  try {
    rows = "__TAURI_INTERNALS__" in window ? await invoke<ReleaseNote[]>("release_history") : await readHistoryFromSite();
  } catch {
    return [];
  }
  return rows
    .filter((row) => RELEASE_TAG.test(row.tag))
    .map((row) => ({ ...row, body: row.body.split(REPEATED_LINE).join("").trim() }))
    .sort((left, right) => (isReleaseNewer(left.tag, right.tag) ? -1 : 1));
}

const RELEASE_TAG = /^\d+\.\d+\.\d+-\d{8}$/;

export async function installNewerRelease(tag: string): Promise<void> {
  if (!releaseSetupAddress(tag)) {
    throw new Error("설치 파일 주소가 올바르지 않습니다.");
  }
  // 안내는 시작할 때 읽은 버전이라, 누른 때의 최신 버전을 다시 확인한다. 확인하지 못하면 안내한 버전을 받는다.
  const latest = await readLatestReleaseTag();
  const target = latest && releaseSetupAddress(latest) && isReleaseNewer(latest, tag) ? latest : tag;
  await invoke("install_newer_release", { tag: target });
}

export function releaseSetupAddress(tag: string): string | null {
  const trimmed = tag.trim();
  if (!RELEASE_TAG.test(trimmed)) {
    return null;
  }
  return `https://github.com/golee75git/EduLanuncher/releases/download/${trimmed}/AILauncher_${trimmed}_x64-setup.exe`;
}

export async function findNewerRelease(): Promise<string | null> {
  const latest = await readLatestReleaseTag();
  if (!latest || !isReleaseNewer(latest, APP_CONFIG.version)) {
    return null;
  }
  return latest;
}
