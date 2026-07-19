import type { SearchItem } from "../hooks/useSearch";

interface ResultItemProps {
  item: SearchItem;
  selected: boolean;
  onClick: () => void;
}

export function ResultItem({ item, selected, onClick }: ResultItemProps) {
  return (
    <div className={`result-item${selected ? " selected" : ""}`} onClick={onClick}>
      <div className="result-info">
        <div className="result-name">{item.name}</div>
        <div className="result-path">{item.path}</div>
      </div>
    </div>
  );
}
