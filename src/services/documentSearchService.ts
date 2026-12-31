import { invoke } from "@tauri-apps/api/core";

export interface DocFolder {
  path: string;
  id: string;
}

export interface DocStatus {
  running: boolean;
  indexed: number;
  skipped: number;
  failed: number;
  cloudSkipped: number;
  current: string;
  message: string;
}

export interface DocHit {
  name: string;
  ext: string;
  snippets: string[];
  /** 이 문서에서 찾은 곳의 수 */
  count: number;
  score: number;
  note: string;
  place: string;
  launchId: string;
  folderId: string;
  iconImage?: string;
}

export interface DocQuery {
  hits: DocHit[];
  hint: string;
  batch: string;
}

export const DOC_SEARCH_HOME_LIMIT = 5;

export interface DocPlace {
  path: string;
  id: string;
  count: number;
}

export interface DocKnownPlace {
  key: string;
  label: string;
  id: string;
  count: number;
}

export interface DocOverview {
  known: DocKnownPlace[];
  folders: DocPlace[];
  indexedAt: number;
  locked: boolean;
}

export function docSearchOverview(): Promise<DocOverview> {
  return invoke("doc_search_overview");
}

export function addKnownDocFolder(key: string): Promise<void> {
  return invoke("doc_search_add_known", { key });
}

export function listDocFolders(): Promise<DocFolder[]> {
  return invoke("doc_search_folders");
}

export function addDocFolder(): Promise<void> {
  return invoke("doc_search_add_folder");
}

export function removeDocFolder(id: string): Promise<void> {
  return invoke("doc_search_remove_folder", { id });
}

export function clearDocIndex(): Promise<void> {
  return invoke("doc_search_clear");
}

export function forgetDocIndex(): Promise<void> {
  return invoke("doc_search_forget");
}

export function docSearchStatus(): Promise<DocStatus> {
  return invoke("doc_search_status");
}

export function startDocIndex(): Promise<void> {
  return invoke("doc_search_start");
}

export function haltDocIndex(): Promise<void> {
  return invoke("doc_search_halt");
}

export function queryDocuments(query: string, limit: number): Promise<DocQuery> {
  return invoke("doc_search_query", { query, limit });
}
