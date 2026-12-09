let handler: (() => void) | null = null;
let waitForClick = false;

export function setSearchFocusHandler(next: (() => void) | null): void {
  handler = next;
}

export function focusSearchInput(): void {
  handler?.();
}

export function holdSearchUntilClick(): void {
  waitForClick = true;
}

export function searchWaitsForClick(): boolean {
  return waitForClick;
}

export function releaseSearchHold(): void {
  waitForClick = false;
}
