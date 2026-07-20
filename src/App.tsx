import { useEffect, useRef, useCallback, useState } from "react";
import { SearchBar } from "./components/SearchBar";
import { ResultList } from "./components/ResultList";
import { Settings } from "./components/Settings";
import { ClipboardManager } from "./components/ClipboardManager";
import { PluginView } from "./components/PluginView";
import { PluginManager } from "./components/PluginManager";
import { useSearch } from "./hooks/useSearch";
import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import type { MouseEvent } from "react";
import type { SearchItem } from "./hooks/useSearch";
import { DEFAULT_SEARCH_ENGINES } from "./types/webSearch";
import { parseCommand, COMMANDS, type CommandDef } from "./utils/commands";
import "./App.css";

const WIN_W = 680;
const BAR_H = 52;
const GAP = 6;
const ITEM_H = 40;
const LIST_PAD = 8;
const LIST_MAX_ROWS = 10;
const SETTINGS_H = 500;

const SETTINGS_ITEM: SearchItem = {
  id: -1,
  name: "TidyDesk 设置",
  pinyin: "tidydeskshezhi",
  acronym: "tdsz",
  path: "tidydesk://settings",
  icon_path: null,
  item_type: "application",
  source: "builtin",
  frequency: 0,
  last_launched: null,
  score: 100,
};

const CLIPBOARD_ITEM: SearchItem = {
  id: -4,
  name: "剪贴板历史",
  pinyin: "jianqiebanglishi",
  acronym: "jqli",
  path: "tidydesk://clipboard",
  icon_path: null,
  item_type: "application",
  source: "builtin",
  frequency: 0,
  last_launched: null,
  score: 95,
};

// 系统命令定义
interface SystemCmd {
  id: string;
  name: string;
  pinyin: string;
  keywords: string[];
  path: string;
}

const SYSTEM_COMMANDS: SystemCmd[] = [
  { id: "shutdown", name: "关机", pinyin: "guanji", keywords: ["关机", "shutdown", "gj"], path: "tidydesk://system/shutdown" },
  { id: "reboot", name: "重启", pinyin: "chongqi", keywords: ["重启", "reboot", "restart", "cq"], path: "tidydesk://system/reboot" },
  { id: "lock", name: "锁屏", pinyin: "suoping", keywords: ["锁屏", "lock", "sp"], path: "tidydesk://system/lock" },
  { id: "hibernate", name: "休眠", pinyin: "xiumian", keywords: ["休眠", "hibernate", "xm"], path: "tidydesk://system/hibernate" },
  { id: "sleep", name: "睡眠", pinyin: "shuimian", keywords: ["睡眠", "sleep", "sm"], path: "tidydesk://system/sleep" },
  { id: "logout", name: "注销", pinyin: "zhuxiao", keywords: ["注销", "logout", "signout", "zx"], path: "tidydesk://system/logout" },
  { id: "open-terminal", name: "打开终端", pinyin: "dakaidazhong", keywords: ["终端", "terminal", "cmd", "powershell"], path: "tidydesk://system/terminal" },
  { id: "open-folder", name: "打开文件夹", pinyin: "dakaiwenjianjia", keywords: ["文件夹", "folder", "finder", "wjj"], path: "tidydesk://system/folder" },
];

// 安全计算器：只允许基本运算
function evalMathExpression(query: string): number | null {
  const trimmed = query.trim();
  // 只允许数字、基本运算符、括号、空格、小数点
  if (!/^[\d\s+\-*/().%^]+$/.test(trimmed)) return null;
  if (trimmed.length < 2) return null;
  if (!/[\+\-\*\/\^%]/.test(trimmed)) return null;
  try {
    // 替换 ^ 为 **（JavaScript 幂运算）
    const expr = trimmed.replace(/\^/g, "**");
    // 使用 Function 构造函数安全求值（不访问外部作用域）
    const result = Function(`"use strict"; return (${expr})`)();
    if (typeof result === "number" && isFinite(result)) {
      return Math.round(result * 1000000) / 1000000;
    }
    return null;
  } catch {
    return null;
  }
}


function matchSettings(query: string): boolean {
  const q = query.trim().toLowerCase();
  if (!q) return false;
  const keywords = ["设置", "setting", "shezhi", "sz"];
  return keywords.some((k) => q.includes(k));
}

function matchClipboard(query: string): boolean {
  const q = query.trim().toLowerCase();
  if (!q) return false;
  const keywords = ["剪贴板", "clipboard", "jianqiebang", "jqb"];
  return keywords.some((k) => q.includes(k));
}

function matchPluginManager(query: string): boolean {
  const q = query.trim().toLowerCase();
  if (!q) return false;
  const keywords = ["插件管理", "插件", "plugin", "plugins", "cj"];
  return keywords.some((k) => q.includes(k));
}

async function resizeToContent(itemCount: number, view: string) {
  const win = getCurrentWindow();
  
  // 特殊视图使用固定高度
  if (view === "settings" || view === "clipboard" || view === "plugin" || view === "plugins") {
    await win.setSize(new LogicalSize(WIN_W, SETTINGS_H));
    return;
  }
  
  // 无结果时只显示搜索框
  if (itemCount === 0) {
    await win.setSize(new LogicalSize(WIN_W, BAR_H + 4));
    return;
  }
  
  // 根据项目数计算高度
  const rows = Math.min(itemCount, LIST_MAX_ROWS);
  const h = BAR_H + GAP + rows * ITEM_H + LIST_PAD + 8; // 额外 8px 给分隔线
  await win.setSize(new LogicalSize(WIN_W, h));
}

// 固定指令类型
interface PinnedCommand {
  id: number | null;
  item_id: number | null;
  name: string;
  pinyin: string;
  acronym: string;
  path: string;
  icon_path: string | null;
  item_type: string;
  sort_order: number;
  created_at: string;
}

function App() {
  const inputRef = useRef<HTMLInputElement | null>(null);
  const [view, setView] = useState<"search" | "settings" | "clipboard" | "plugin" | "plugins">("search");
  const [pluginView, setPluginView] = useState<{ pluginId: string; mainFile: string; searchQuery: string } | null>(null);
  const [selectedIndex, setSelectedIndex] = useState(0);
  const [placeholder, setPlaceholder] = useState("Hi, TidyDesk");
  const [shortcut, setShortcut] = useState("Ctrl+Space");
  const [pinnedCommands, setPinnedCommands] = useState<PinnedCommand[]>([]);
  const pinnedIds = pinnedCommands.reduce((set, p) => { if (p.id) set.add(p.id); return set; }, new Set<number>());

  const handleLaunch = useCallback(() => {
    getCurrentWindow().hide();
    setView("search");
    setSelectedIndex(0);
  }, []);

  const handleSettingsChange = useCallback((patch: { placeholder?: string; shortcut?: string }) => {
    if (patch.placeholder !== undefined) {
      setPlaceholder(patch.placeholder || "Hi, TidyDesk");
    }
    if (patch.shortcut !== undefined) setShortcut(patch.shortcut);
  }, []);

  const {
    query, results, recentApps, loading,
    setQuery, setComposing, commitQuery, launchItem, reloadRecent,
  } = useSearch(handleLaunch);

  // 输入法组合状态管理：组合期间跳过搜索，结束时立即搜索
  const handleComposingChange = useCallback((composing: boolean) => {
    setComposing(composing);
    if (!composing) commitQuery();
  }, [setComposing, commitQuery]);

  const isSearching = query.trim().length > 0;

  // 插件搜索结果
  const [pluginResults, setPluginResults] = useState<SearchItem[]>([]);
  
  // 搜索插件
  useEffect(() => {
    if (!isSearching) {
      setPluginResults([]);
      return;
    }
    
    const timer = setTimeout(() => {
      invoke<any[]>("search_plugins", { query: query.trim() })
        .then((plugins) => {
          const items: SearchItem[] = plugins.map((p, i) => ({
            id: -(200 + i),
            name: p.search_query 
              ? `${p.name}：${p.search_query}` 
              : `${p.keyword} - ${p.name}`,
            pinyin: p.keyword,
            acronym: p.keyword,
            path: `plugin://${p.plugin_id}/${p.keyword}`,
            icon_path: p.icon || null,
            item_type: "plugin",
            source: "plugin",
            frequency: 0,
            last_launched: null,
            score: p.score || 80,
            plugin_id: p.plugin_id,
            keyword_type: p.keyword_type || "action",
            main: p.main,
            action_type: p.action?.type,
            action_data: p.action,
            search_query: p.search_query,
          }));
          setPluginResults(items);
        })
        .catch(() => setPluginResults([]));
    }, 150);
    
    return () => clearTimeout(timer);
  }, [query, isSearching]);
  const showSettingsItem = matchSettings(query);
  const showClipboardItem = matchClipboard(query);
  const showPluginManager = matchPluginManager(query);

  const PLUGIN_MANAGER_ITEM: SearchItem = {
    id: -5,
    name: "插件管理",
    pinyin: "chajianguanli",
    acronym: "cjgl",
    path: "tidydesk://plugins",
    icon_path: null,
    item_type: "application",
    source: "builtin",
    frequency: 0,
    last_launched: null,
    score: 100,
  };

  // 加载固定指令
  const loadPinnedCommands = useCallback(async () => {
    try {
      const pinned = await invoke<PinnedCommand[]>("get_pinned_commands");
      setPinnedCommands(pinned);
    } catch (error) {
      console.error("Failed to load pinned commands:", error);
    }
  }, []);

  useEffect(() => {
    loadPinnedCommands();
  }, [loadPinnedCommands]);

  // 固定指令
  const handlePin = useCallback(async (item: SearchItem) => {
    try {
      await invoke("pin_command", {
        itemId: item.id > 0 ? item.id : null,
        name: item.name,
        pinyin: item.pinyin,
        acronym: item.acronym,
        path: item.path,
        iconPath: item.icon_path,
        itemType: item.item_type,
      });
      await loadPinnedCommands();
    } catch (error) {
      console.error("Failed to pin command:", error);
    }
  }, [loadPinnedCommands]);

  // 取消固定
  const handleUnpin = useCallback(async (item: SearchItem) => {
    try {
      await invoke("unpin_command_by_path", { path: item.path });
      await loadPinnedCommands();
    } catch (error) {
      console.error("Failed to unpin command:", error);
    }
  }, [loadPinnedCommands]);

  // 系统命令匹配（需要至少2个字符）
  // - 中文关键词：查询是关键词的前缀（如 "关" 匹配 "关机"）
  // - 拼音：查询是拼音的前缀（如 "guanji" 匹配 "关机"）
  // - 英文关键词：要求查询长度>=3 且是关键词前缀（避免 "sh" 匹配 "shutdown"）
  const matchedCommands = isSearching && query.trim().length >= 2 ? SYSTEM_COMMANDS.filter(cmd => {
    const q = query.trim().toLowerCase();
    const pinyinMatch = cmd.pinyin.startsWith(q);
    const keywordMatch = cmd.keywords.some(k => {
      const isChinese = /[\u4e00-\u9fff]/.test(k);
      if (isChinese) return k.startsWith(q);
      // 英文关键词要求更长的前缀才匹配
      return q.length >= 3 && k.startsWith(q);
    });
    return keywordMatch || pinyinMatch;
  }) : [];

  // 计算器
  const calcResult = isSearching ? evalMathExpression(query) : null;

  // 构建列表
  // 搜索模式：计算器结果 > 设置项 > 剪贴板 > 搜索结果 > 系统命令 > 网页搜索
  // 空模式：固定指令 > 最近使用
  const pinnedItems: SearchItem[] = pinnedCommands.map(p => ({
    id: p.item_id ?? -(p.id ?? 0),
    name: p.name,
    pinyin: p.pinyin,
    acronym: p.acronym,
    path: p.path,
    icon_path: p.icon_path,
    item_type: p.item_type,
    source: "pinned",
    frequency: 0,
    last_launched: null,
    score: 0,
  }));

  // 网页搜索结果
  const webSearchItems: SearchItem[] = isSearching && query.trim().length > 0
    ? DEFAULT_SEARCH_ENGINES.filter(e => e.enabled).slice(0, 3).map((engine, i) => ({
        id: -(100 + i),
        name: `在 ${engine.name} 中搜索 "${query.trim()}"`,
        pinyin: "",
        acronym: "",
        path: `tidydesk://websearch/${engine.id}?q=${encodeURIComponent(query.trim())}`,
        icon_path: engine.icon ?? null,
        item_type: "web_search",
        source: "builtin",
        frequency: 0,
        last_launched: null,
        score: 85 - i,
      }))
    : [];

  // 搜索结果（不含固定项）
  const searchResults: SearchItem[] = isSearching
    ? [
        ...(calcResult !== null
          ? [{
              id: -3, name: `= ${calcResult}`,
              pinyin: "", acronym: "",
              path: "tidydesk://calc",
              icon_path: null, item_type: "calculator",
              source: "builtin", frequency: 0, last_launched: null, score: 200,
            }]
          : []),
        ...(showSettingsItem ? [SETTINGS_ITEM] : []),
        ...(showClipboardItem ? [CLIPBOARD_ITEM] : []),
        ...(showPluginManager ? [PLUGIN_MANAGER_ITEM] : []),
        ...pluginResults,
        ...results,
        ...matchedCommands.map(cmd => ({
          id: -2, name: cmd.name,
          pinyin: cmd.pinyin, acronym: cmd.keywords[0],
          path: cmd.path,
          icon_path: null, item_type: "system_command",
          source: "builtin", frequency: 0, last_launched: null, score: 30,
        })),
        ...webSearchItems,
      ]
    : [...recentApps];

  // 固定项始终置顶，搜索时过滤匹配的固定项
  const matchedPinned = isSearching
    ? pinnedItems.filter(p => {
        const q = query.trim().toLowerCase();
        return p.name.toLowerCase().includes(q) || p.pinyin.includes(q) || p.acronym.includes(q);
      })
    : pinnedItems;

  // 合并：固定项（去重）+ 搜索结果/最近使用
  const pinnedPaths = new Set(matchedPinned.map(p => p.path));
  const pinnedPathSet = new Set(pinnedCommands.map(p => p.path));
  const list: SearchItem[] = [
    ...matchedPinned,
    ...searchResults.filter(r => !pinnedPaths.has(r.path)),
  ];
  const showList = list.length > 0;

  // 查询变化时重置选中索引
  useEffect(() => {
    setSelectedIndex(0);
  }, [query]);

  // 监听后端 "显示窗口" 事件
  useEffect(() => {
    const unlistenPromise = listen("tidydesk://show", () => {
      setQuery("");
      setView("search");
      setSelectedIndex(0);
      loadPinnedCommands();
      reloadRecent();
      setTimeout(() => inputRef.current?.focus(), 30);
    });
    setTimeout(() => inputRef.current?.focus(), 100);
    return () => { unlistenPromise.then(fn => fn()); };
  }, [setQuery, loadPinnedCommands, reloadRecent]);

  // 启动时加载设置并应用到主题
  useEffect(() => {
    invoke<{
      placeholder: string;
      accent_color: string;
      theme: string;
      opacity: number;
      shortcut: string;
      autostart: boolean;
    }>("load_settings")
      .then((s) => {
        if (s.placeholder) setPlaceholder(s.placeholder);
        else setPlaceholder("Hi, TidyDesk");
        if (s.shortcut) setShortcut(s.shortcut);
        // 应用主题、强调色到根元素（确保启动时与设置面板一致）
        const root = document.documentElement;
        root.style.setProperty("--accent", s.accent_color);
        root.classList.remove("theme-dark", "theme-light");
        if (s.theme === "light") root.classList.add("theme-light");
        
      })
      .catch(() => {});
  }, []);

  // 根据结果动态调整窗口高度
  useEffect(() => {
    resizeToContent(list.length, view);
  }, [list.length, view]);

  const handleItemClick = useCallback((item: SearchItem) => {
    
    if (item.path === "tidydesk://settings") {
      setView("settings");
      return;
    }
    if (item.path === "tidydesk://clipboard") {
      setView("clipboard");
      return;
    }
    // 系统命令
    if (item.path.startsWith("tidydesk://system/")) {
      const cmdId = item.path.replace("tidydesk://system/", "");
      invoke("run_system_command", { command: cmdId }).catch(console.error);
      getCurrentWindow().hide();
      return;
    }
    // 插件管理
    if (item.path === "tidydesk://plugins") {
      setView("plugins");
      return;
    }
    // 计算器结果 — 复制到剪贴板
    if (item.path === "tidydesk://calc") {
      const val = item.name.replace("= ", "");
      navigator.clipboard.writeText(val).catch(() => {});
      getCurrentWindow().hide();
      return;
    }
    // 网页搜索
    if (item.path.startsWith("tidydesk://websearch/")) {
      const afterPrefix = item.path.replace("tidydesk://websearch/", "");
      const [engineId, queryPart] = afterPrefix.split("?");
      const query = new URLSearchParams(queryPart).get("q");
      const engine = DEFAULT_SEARCH_ENGINES.find(e => e.id === engineId);
      if (engine && query) {
        const searchUrl = engine.url.replace("{q}", query);
        invoke("open_url", { url: searchUrl }).catch(console.error);
      }
      getCurrentWindow().hide();
      return;
    }
    // 插件动作
    if (item.source === "plugin") {
      // UI 类型插件
      if (item.keyword_type === "ui" && item.plugin_id && item.main) {
        setPluginView({
          pluginId: item.plugin_id,
          mainFile: item.main,
          searchQuery: item.search_query || "",
        });
        setView("plugin");
        return;
      }
      
      // Action 类型插件
      if (item.action_type) {
        const actionData = { ...item.action_data };
        if (item.search_query && actionData.url) {
          actionData.url = actionData.url.replace("{q}", encodeURIComponent(item.search_query));
        }
        invoke("execute_plugin_action", { 
          actionType: item.action_type, 
          actionData: actionData,
          searchQuery: item.search_query || null,
        }).catch(console.error);
        getCurrentWindow().hide();
        return;
      }
    }
    launchItem(item);
  }, [launchItem]);

  const handleKeyDown = useCallback((e: React.KeyboardEvent) => {
    if (view === "settings" || view === "clipboard") {
      if (e.key === "Escape") {
        e.preventDefault();
        setView("search");
        setTimeout(() => inputRef.current?.focus(), 50);
      }
      return;
    }
    switch (e.key) {
      case "ArrowDown":
        e.preventDefault();
        setSelectedIndex((prev) => Math.min(prev + 1, list.length - 1));
        break;
      case "ArrowUp":
        e.preventDefault();
        setSelectedIndex((prev) => Math.max(prev - 1, 0));
        break;
      case "Enter":
        e.preventDefault();
        if (list[selectedIndex]) handleItemClick(list[selectedIndex]);
        break;
      case "Escape":
        e.preventDefault();
        if (query.trim()) setQuery("");
        else getCurrentWindow().hide();
        break;
    }
  }, [list, selectedIndex, handleItemClick, query, setQuery, view]);

  const handleBarMouseDown = useCallback(async (e: MouseEvent) => {
    const target = e.target as HTMLElement;
    if (target.tagName === "INPUT" || target.closest("input")) return;
    await invoke("set_dragging", { state: true });
    try {
      await getCurrentWindow().startDragging();
    } finally {
      await invoke("set_dragging", { state: false });
    }
  }, []);

  return (
    <div className="app">
      {view !== "settings" && view !== "clipboard" && (
      <div className="bar" onMouseDown={handleBarMouseDown}>
        <SearchBar
          value={query}
          onChange={setQuery}
          onKeyDown={handleKeyDown}
          onComposingChange={handleComposingChange}
          inputRef={inputRef}
          loading={loading}
          placeholder={placeholder}
          disabled={false}
          shortcut={shortcut}
        />
      </div>
      )}
      {view === "settings" ? (
        <Settings onBack={() => setView("search")} onChange={handleSettingsChange} />
      ) : view === "clipboard" ? (
        <ClipboardManager onClose={() => setView("search")} />
      ) : view === "plugins" ? (
        <PluginManager onBack={() => {
          setView("search");
          setTimeout(() => inputRef.current?.focus(), 50);
        }} onKeywordClick={(keyword) => {
          setView("search");
          setQuery(keyword);
          setTimeout(() => inputRef.current?.focus(), 50);
        }} />
      ) : view === "plugin" && pluginView ? (
        <PluginView
          pluginId={pluginView.pluginId}
          mainFile={pluginView.mainFile}
          searchQuery={pluginView.searchQuery}
          onBack={() => {
            setView("search");
            setPluginView(null);
            setTimeout(() => inputRef.current?.focus(), 50);
          }}
        />
      ) : showList ? (
        <div className="list">
          <ResultList
            results={list}
            selectedIndex={selectedIndex}
            onLaunch={handleItemClick}
            pinnedIds={pinnedIds}
            pinnedPaths={pinnedPathSet}
            onPin={handlePin}
            onUnpin={handleUnpin}
          />
        </div>
      ) : null}
    </div>
  );
}

export default App;

