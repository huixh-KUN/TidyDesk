import { useState, useEffect, useCallback, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Clipboard, Trash2, Copy, Search, X, FileText, Image, File } from "lucide-react";
import type { ClipboardItem, ClipboardStats } from "../types/clipboard";

interface ClipboardManagerProps {
  onClose: () => void;
}

export function ClipboardManager({ onClose }: ClipboardManagerProps) {
  const [items, setItems] = useState<ClipboardItem[]>([]);
  const [stats, setStats] = useState<ClipboardStats | null>(null);
  const [loading, setLoading] = useState(true);
  const [searchQuery, setSearchQuery] = useState("");
  const [page, setPage] = useState(0);
  const [hasMore, setHasMore] = useState(true);
  const [filter, setFilter] = useState<"all" | "text" | "image" | "file">("all");
  const listRef = useRef<HTMLDivElement>(null);
  const pageSize = 20;

  const loadItems = useCallback(async (pageNum: number, search?: string) => {
    setLoading(true);
    try {
      const filterParam = search || undefined;
      const [history, statsData] = await Promise.all([
        invoke<{ items: ClipboardItem[]; total: number }>("clipboard_get_history", {
          page: pageNum,
          pageSize,
          filter: filterParam,
        }),
        invoke<ClipboardStats>("clipboard_get_stats"),
      ]);

      if (pageNum === 0) {
        setItems(history.items);
      } else {
        setItems(prev => [...prev, ...history.items]);
      }
      setHasMore(history.items.length === pageSize);
      setStats(statsData);
    } catch (error) {
      console.error("Failed to load clipboard history:", error);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    loadItems(0, searchQuery);
  }, []);

  const handleSearch = useCallback(async () => {
    setPage(0);
    await loadItems(0, searchQuery);
  }, [searchQuery, loadItems]);

  const handleCopy = useCallback(async (item: ClipboardItem) => {
    if (item.content) {
      await invoke("clipboard_write_text", { text: item.content });
      onClose();
    }
  }, [onClose]);

  const handleDelete = useCallback(async (id: string) => {
    try {
      await invoke("clipboard_delete", { id });
      setItems(prev => prev.filter(item => item.id !== id));
      setStats(prev => prev ? { ...prev, total_items: prev.total_items - 1 } : null);
    } catch (error) {
      console.error("Failed to delete clipboard item:", error);
    }
  }, []);

  const handleClear = useCallback(async () => {
    try {
      await invoke("clipboard_clear", { contentType: filter === "all" ? null : filter });
      setItems([]);
      setStats(prev => prev ? { ...prev, total_items: 0 } : null);
    } catch (error) {
      console.error("Failed to clear clipboard:", error);
    }
  }, [filter]);

  const loadMore = useCallback(async () => {
    if (!loading && hasMore) {
      const nextPage = page + 1;
      setPage(nextPage);
      await loadItems(nextPage, searchQuery);
    }
  }, [loading, hasMore, page, searchQuery, loadItems]);

  const handleScroll = useCallback(() => {
    if (listRef.current) {
      const { scrollTop, scrollHeight, clientHeight } = listRef.current;
      if (scrollTop + clientHeight >= scrollHeight - 50) {
        loadMore();
      }
    }
  }, [loadMore]);

  const filteredItems = filter === "all" ? items : items.filter(item => item.content_type === filter);

  const getTypeIcon = (type: string) => {
    switch (type) {
      case "text": return <FileText size={16} />;
      case "image": return <Image size={16} />;
      case "file": return <File size={16} />;
      default: return <FileText size={16} />;
    }
  };

  const formatTime = (dateStr: string) => {
    try {
      const date = new Date(dateStr);
      const now = new Date();
      const diffMs = now.getTime() - date.getTime();
      const diffMins = Math.floor(diffMs / 60000);
      const diffHours = Math.floor(diffMs / 3600000);
      const diffDays = Math.floor(diffMs / 86400000);

      if (diffMins < 1) return "刚刚";
      if (diffMins < 60) return `${diffMins}分钟前`;
      if (diffHours < 24) return `${diffHours}小时前`;
      if (diffDays < 7) return `${diffDays}天前`;
      return date.toLocaleDateString();
    } catch {
      return "";
    }
  };

  return (
    <div className="clipboard-panel">
      <div className="clipboard-header">
        <div className="clipboard-title">
          <Clipboard size={18} />
          <span>剪贴板历史</span>
          {stats && <span className="clipboard-count">{stats.total_items}</span>}
        </div>
        <button className="clipboard-close" onClick={onClose}>
          <X size={18} />
        </button>
      </div>

      <div className="clipboard-toolbar">
        <div className="clipboard-search">
          <Search size={14} />
          <input
            type="text"
            placeholder="搜索剪贴板..."
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && handleSearch()}
          />
          {searchQuery && (
            <button onClick={() => { setSearchQuery(""); loadItems(0); }}>
              <X size={14} />
            </button>
          )}
        </div>

        <div className="clipboard-filters">
          {(["all", "text", "image", "file"] as const).map((type) => (
            <button
              key={type}
              className={`filter-btn ${filter === type ? "active" : ""}`}
              onClick={() => setFilter(type)}
            >
              {type === "all" ? "全部" : type === "text" ? "文本" : type === "image" ? "图片" : "文件"}
            </button>
          ))}
        </div>

        <button className="clipboard-clear" onClick={handleClear} disabled={items.length === 0}>
          <Trash2 size={14} />
          清空
        </button>
      </div>

      <div className="clipboard-list" ref={listRef} onScroll={handleScroll}>
        {filteredItems.length === 0 ? (
          <div className="clipboard-empty">
            <Clipboard size={48} />
            <p>暂无剪贴板记录</p>
          </div>
        ) : (
          filteredItems.map((item) => (
            <div key={item.id} className="clipboard-item" onClick={() => handleCopy(item)}>
              <div className="clipboard-item-icon">
                {getTypeIcon(item.content_type)}
              </div>
              <div className="clipboard-item-content">
                <div className="clipboard-item-preview">
                  {item.preview || item.content || "无内容"}
                </div>
                <div className="clipboard-item-meta">
                  <span className="clipboard-item-time">{formatTime(item.created_at)}</span>
                  {item.source_app && (
                    <span className="clipboard-item-source">{item.source_app}</span>
                  )}
                </div>
              </div>
              <div className="clipboard-item-actions">
                <button
                  className="clipboard-action"
                  onClick={(e) => { e.stopPropagation(); handleCopy(item); }}
                  title="复制"
                >
                  <Copy size={14} />
                </button>
                <button
                  className="clipboard-action delete"
                  onClick={(e) => { e.stopPropagation(); handleDelete(item.id); }}
                  title="删除"
                >
                  <Trash2 size={14} />
                </button>
              </div>
            </div>
          ))
        )}
        {loading && <div className="clipboard-loading">加载中...</div>}
      </div>
    </div>
  );
}
