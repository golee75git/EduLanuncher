import type { ToolItem } from "../types/tool";
import { ToolCard } from "./ToolCard";

interface FavoriteGridProps {
  tools: ToolItem[];
  selectedId?: string;
  emptyText?: string;
  layout?: "grid" | "list";
  columns?: 1 | 2 | 3;
  onLaunch: (tool: ToolItem) => void;
  onFavorite: (tool: ToolItem) => void;
  onEdit: (tool: ToolItem) => void;
  onDelete: (tool: ToolItem) => void;
}

export function FavoriteGrid({
  tools,
  selectedId,
  emptyText = "즐겨찾기 도구가 없습니다. + 버튼으로 추가하세요.",
  layout = "list",
  columns = 1,
  onLaunch,
  onFavorite,
  onEdit,
  onDelete,
}: FavoriteGridProps) {
  if (tools.length === 0) {
    return <p className="px-1 text-sm text-quiet">{emptyText}</p>;
  }

  if (layout === "list") {
    const gridClass =
      columns === 3
        ? "skin-items grid grid-cols-3 gap-1"
        : columns === 2
          ? "skin-items grid grid-cols-2 gap-1"
          : "skin-items space-y-1";
    return (
      <div className={gridClass}>
        {tools.map((tool) => (
          <ToolCard
            key={tool.id}
            tool={tool}
            layout="row"
            selected={tool.id === selectedId}
            onLaunch={onLaunch}
            onFavorite={onFavorite}
            onEdit={onEdit}
            onDelete={onDelete}
          />
        ))}
      </div>
    );
  }

  return (
    <div className="grid grid-cols-3 gap-2">
      {tools.map((tool) => (
        <ToolCard
          key={tool.id}
          tool={tool}
          compact
          selected={tool.id === selectedId}
          onLaunch={onLaunch}
          onFavorite={onFavorite}
          onEdit={onEdit}
          onDelete={onDelete}
        />
      ))}
    </div>
  );
}
