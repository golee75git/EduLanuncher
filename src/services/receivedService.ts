import { invoke } from "@tauri-apps/api/core";
import { launchResult, openFolder } from "./windowService";

export interface ReceivedFile {
  name: string;
  place: string;
  arrivedMs: number;
  folderOnly: boolean;
  launchId: string;
  folderId: string;
  iconImage?: string;
}

export interface ReceivedFolder {
  id: string;
  label: string;
}

export interface WorkPlace {
  id: string;
  name: string;
  place: string;
  arrivedMs: number;
}

export interface ReceivedList {
  files: ReceivedFile[];
  folders: ReceivedFolder[];
  places: WorkPlace[];
}

export type FileKind = "received" | "edited";

let queue: Promise<unknown> = Promise.resolve();

/** 새 목록은 앞의 임시 번호를 지운다. 겹쳐 보내지 않고 차례로 읽는다. */
function inTurn(command: string, limit: number): Promise<ReceivedList> {
  const next = queue.then(() => invoke<ReceivedList>(command, { limit }));
  queue = next.catch(() => undefined);
  return next;
}

export function listReceived(limit: number): Promise<ReceivedList> {
  return inTurn("list_received_files", limit);
}

/** 고친 문서와 그 문서가 있는 폴더. */
export function listEdited(limit: number): Promise<ReceivedList> {
  return inTurn("list_edited_files", limit);
}

/** 결과의 error가 "missing"이면 그사이에 지워지거나 옮겨진 파일이다. */
export function openReceived(launchId: string) {
  return launchResult(launchId);
}

export function openReceivedPlace(folderId: string) {
  return openFolder(folderId);
}

export function addReceivedFolder(): Promise<boolean> {
  return invoke<boolean>("add_received_folder");
}

export function removeReceivedFolder(id: string): Promise<void> {
  return invoke<void>("remove_received_folder", { id });
}
