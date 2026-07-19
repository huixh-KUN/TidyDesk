import { Search } from "lucide-react";
import { useCallback } from "react";

interface SearchBarProps {
  value: string;
  onChange: (value: string) => void;
  onKeyDown: (e: React.KeyboardEvent) => void;
  onComposingChange?: (composing: boolean) => void;
  inputRef?: React.RefObject<HTMLInputElement | null>;
  loading?: boolean;
  placeholder?: string;
  disabled?: boolean;
  shortcut?: string;
}

/** 将 "Ctrl+Space" 格式化为 <kbd>Ctrl</kbd><kbd>Space</kbd> */
function formatShortcut(shortcut: string) {
  return shortcut.split("+").map((k) => `<kbd>${k}</kbd>`).join("");
}

export function SearchBar({ value, onChange, onKeyDown, onComposingChange, inputRef, loading, placeholder, disabled, shortcut }: SearchBarProps) {
  const handleCompositionStart = useCallback(() => {
    onComposingChange?.(true);
  }, [onComposingChange]);

  const handleCompositionEnd = useCallback((e: React.CompositionEvent<HTMLInputElement>) => {
    onComposingChange?.(false);
    // 组合结束后，确保最终值同步并触发搜索
    onChange(e.currentTarget.value);
  }, [onComposingChange, onChange]);

  return (
    <div className="search-bar">
      <Search size={20} className="search-icon" strokeWidth={2} />
      <input
        ref={inputRef}
        type="text"
        value={value}
        onChange={(e) => onChange(e.target.value)}
        onKeyDown={onKeyDown}
        onCompositionStart={handleCompositionStart}
        onCompositionEnd={handleCompositionEnd}
        placeholder={placeholder ?? "Hi, TidyDesk"}
        spellCheck={false}
        autoFocus
        disabled={disabled}
      />
      {!disabled && (
        loading ? (
          <div className="loading-dot" />
        ) : !value ? (
          <span
            className="hotkey-hint"
            dangerouslySetInnerHTML={{ __html: formatShortcut(shortcut ?? "Ctrl+Space") }}
          />
        ) : null
      )}
    </div>
  );
}