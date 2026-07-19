import { useState, useCallback, useRef, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";

export interface SearchItem {
  id: number;
  name: string;
  pinyin: string;
  acronym: string;
  path: string;
  icon_path: string | null;
  item_type: string;
  source: string;
  frequency: number;
  last_launched: string | null;
  score: number;
  // 插件相关字段
  plugin_id?: string;
  keyword_type?: string;
  main?: string;
  action_type?: string;
  action_data?: any;
  search_query?: string;
}

interface UseSearchReturn {
  query: string;
  results: SearchItem[];
  recentApps: SearchItem[];
  selectedIndex: number;
  loading: boolean;
  setQuery: (q: string) => void;
  setComposing: (composing: boolean) => void;
  commitQuery: () => void;
  selectNext: () => void;
  selectPrev: () => void;
  launchSelected: () => void;
  launchItem: (item: SearchItem) => void;
  reloadRecent: () => void;
}

export function useSearch(onLaunch?: () => void): UseSearchReturn {
  const [query, setQueryState] = useState("");
  const [results, setResults] = useState<SearchItem[]>([]);
  const [recentApps, setRecentApps] = useState<SearchItem[]>([]);
  const [selectedIndex, setSelectedIndex] = useState(0);
  const [loading, setLoading] = useState(false);
  const debounceTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const isComposing = useRef(false);
  const latestQuery = useRef("");

  // Load recent apps on mount
  useEffect(() => {
    invoke<SearchItem[]>("get_recent_apps")
      .then(setRecentApps)
      .catch(() => {});
  }, []);

  const performSearch = useCallback(async (q: string) => {
    if (!q.trim()) {
      setResults([]);
      setSelectedIndex(0);
      setLoading(false);
      return;
    }
    setLoading(true);
    try {
      const res = await invoke<SearchItem[]>("search_items", { query: q });
      setResults(res);
      setSelectedIndex(0);
    } catch {
      setResults([]);
    } finally {
      setLoading(false);
    }
  }, []);

  // 更新查询值，但只在非组合状态下触发搜索
  const setQuery = useCallback((q: string) => {
    latestQuery.current = q;
    setQueryState(q);
    setSelectedIndex(0);
    if (debounceTimer.current) clearTimeout(debounceTimer.current);
    // 输入法组合期间不触发搜索，等 commitQuery 再搜
    if (!isComposing.current) {
      debounceTimer.current = setTimeout(() => performSearch(q), 100);
    }
  }, [performSearch]);

  // 标记输入法组合状态
  const setComposing = useCallback((composing: boolean) => {
    isComposing.current = composing;
  }, []);

  // 输入法组合结束时立即触发搜索
  const commitQuery = useCallback(() => {
    if (debounceTimer.current) clearTimeout(debounceTimer.current);
    const q = latestQuery.current;
    if (q.trim()) {
      performSearch(q);
    }
  }, [performSearch]);

  const selectNext = useCallback(() => {
    const list = query.trim() ? results : recentApps;
    setSelectedIndex((prev) => Math.min(prev + 1, list.length - 1));
  }, [results.length, recentApps.length, query]);

  const selectPrev = useCallback(() => {
    setSelectedIndex((prev) => Math.max(prev - 1, 0));
  }, []);

  const launchItem = useCallback(async (item: SearchItem) => {
    try {
      // base64 编码路径，避免 Tauri IPC 中文路径乱码
      const encodedPath = btoa(unescape(encodeURIComponent(item.path)));
      await invoke("launch_item", { id: item.id, path: encodedPath });
      onLaunch?.();
      invoke<SearchItem[]>("get_recent_apps").then(setRecentApps).catch(() => {});
    } catch (e) {
      console.error("Launch failed:", e);
    }
  }, [onLaunch]);

  const reloadRecent = useCallback(() => {
    invoke<SearchItem[]>("get_recent_apps").then(setRecentApps).catch(() => {});
  }, []);

  const launchSelected = useCallback(() => {
    const list = query.trim() ? results : recentApps;
    if (list.length > 0 && list[selectedIndex]) {
      launchItem(list[selectedIndex]);
    }
  }, [results, recentApps, selectedIndex, launchItem]);

  useEffect(() => {
    return () => { if (debounceTimer.current) clearTimeout(debounceTimer.current); };
  }, []);

  return { query, results, recentApps, selectedIndex, loading, setQuery, setComposing, commitQuery, selectNext, selectPrev, launchSelected, launchItem, reloadRecent };
}