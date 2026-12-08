import { isLauncherBackup, parseLauncherBackup, type LauncherBackup } from "./backupService";
import { parseNoticePack, readJsonFile } from "./noticePackService";
import { parseLauncherPack } from "./launcherPackService";
import {
  isSharePack,
  parseSharePack,
  shareLauncherPack,
  shareNoticePack,
} from "./sharePackService";
import type { LauncherPack } from "../data/educationPack";
import type { NoticePack } from "../types/notice";
import { parseHandoverText, type HandoverBox } from "./workHandoverService";

export function isPackPath(path: string): boolean {
  return /\.(edupack|json)$/i.test(path.trim());
}

export const isNoticePackPath = isPackPath;

export type PackOpenResult =
  | { mode: "done"; message: string }
  | { mode: "notice-pick"; pack: NoticePack; sitePack?: LauncherPack }
  | { mode: "tool-pick"; pack: LauncherPack }
  | { mode: "backup-pick"; backup: LauncherBackup }
  | { mode: "work-handover"; box: HandoverBox };

export async function applyNoticePackFromPath(path: string): Promise<PackOpenResult> {
  return openPackFromPath(path);
}

export async function applyPackFromText(contents: string): Promise<PackOpenResult> {
  return openPackFromText(contents);
}

export async function applyPackFromPath(path: string): Promise<PackOpenResult> {
  return openPackFromPath(path);
}

export async function openPackFromPath(id: string): Promise<PackOpenResult> {
  return openPackFromText(await readJsonFile(id));
}

export async function openPackFromText(contents: string): Promise<PackOpenResult> {
  if (contents.length > 2 * 1024 * 1024) {
    throw new Error("파일이 너무 큽니다.");
  }
  let parsed: unknown;
  try {
    parsed = JSON.parse(contents);
  } catch {
    throw new Error("Pack 형식이 올바르지 않습니다.");
  }
  if (isWorkHandoverPack(parsed)) {
    return { mode: "work-handover", box: await parseHandoverText(contents) };
  }
  if (contents.length > 256 * 1024) {
    throw new Error("파일이 너무 큽니다.");
  }
  return openParsedPack(parsed);
}

export function isWorkHandoverPack(parsed: unknown): boolean {
  if (!parsed || typeof parsed !== "object") {
    return false;
  }
  return (parsed as { kind?: unknown }).kind === "work-handover";
}

async function openParsedPack(parsed: unknown): Promise<PackOpenResult> {
  if (!parsed || typeof parsed !== "object") {
    throw new Error("Pack 형식이 올바르지 않습니다.");
  }
  if (isLauncherBackup(parsed)) {
    return { mode: "backup-pick", backup: parseLauncherBackup(parsed) };
  }
  if (isSharePack(parsed)) {
    const share = parseSharePack(parsed);
    return {
      mode: "notice-pick",
      pack: shareNoticePack(share),
      sitePack: shareLauncherPack(share) ?? undefined,
    };
  }
  const source = parsed as Record<string, unknown>;
  if (Array.isArray(source.notices)) {
    return { mode: "notice-pick", pack: parseNoticePack(parsed) };
  }
  if (Array.isArray(source.tools)) {
    return { mode: "tool-pick", pack: parseLauncherPack(parsed) };
  }
  throw new Error("공지 Pack 또는 바로가기 Pack이 아닙니다.");
}
