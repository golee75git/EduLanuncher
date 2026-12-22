import type { MouseEvent } from "react";
import type { ToolItem } from "../types/tool";

/** 폴더와 프로그램은 마우스로 두 번 눌러야 연다. 사이트·파일 등은 한 번 누르면 연다. */
export function needsDoubleClick(tool: ToolItem): boolean {
  return tool.type === "folder" || tool.type === "app";
}

/**
 * 도구 단추에 붙일 클릭 처리. 폴더·프로그램은 한 번 누르면 아무 일도 없고 더블클릭에서 연다.
 * 키보드(Enter, Space)로 누른 것은 detail이 0이라 그대로 바로 연다.
 */
export function launchClick(tool: ToolItem, launch: () => void) {
  if (!needsDoubleClick(tool)) {
    return { onClick: launch };
  }
  return {
    onClick: (event: MouseEvent) => {
      if (event.detail === 0) {
        launch();
      }
    },
    onDoubleClick: launch,
  };
}

/** 마우스를 올렸을 때 보이는 설명 끝에 붙일 안내. */
export function doubleClickHint(tool: ToolItem): string {
  return needsDoubleClick(tool) ? "더블클릭하여 열기" : "";
}
