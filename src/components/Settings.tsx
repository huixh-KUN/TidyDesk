import { useState, useEffect, useCallback, useRef } from "react";
import {
  ArrowLeft, Settings2, Search,
  Database, Info, RefreshCw, Pin,
  Clipboard, Globe, FolderOpen, Trash2,
} from "lucide-react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { DEFAULT_SEARCH_ENGINES } from "../types/webSearch";

interface SettingsProps {
  onBack: () => void;
  onChange?: (patch: { placeholder?: string; shortcut?: string }) => void;
}

interface ScanFolders {
  documents: boolean;
  downloads: boolean;
  pictures: boolean;
  videos: boolean;
  music: boolean;
}

interface AppSettings {
  placeholder: string;
  accent_color: string;
  theme: string;
  opacity: number;
  shortcut: string;
  autostart: boolean;
  scan_folders: ScanFolders;
}

interface LocalShortcut {
  id: number | null;
  name: string;
  alias: string | null;
  path: string;
  shortcut_type: string;
  icon_path: string | null;
  pinyin: string;
  acronym: string;
  created_at: string;
}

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

const ACCENT_COLORS = [
  { name: "蓝色", value: "#7aa2ff" },
  { name: "紫色", value: "#b07aff" },
  { name: "绿色", value: "#34d399" },
  { name: "橙色", value: "#f59e0b" },
  { name: "红色", value: "#ef4444" },
  { name: "粉色", value: "#ec4899" },
];

const PRESET_SHORTCUTS = [
  "Ctrl+Space", "Alt+Space", "Alt+Z",
  "Alt+S", "Ctrl+Shift+Space", "Alt+Q",
];

const SIDEBAR_ITEMS = [
  { id: "general", label: "通用设置", icon: Settings2 },
  { id: "search", label: "搜索设置", icon: Search },
  { id: "shortcuts", label: "本地快捷方式", icon: FolderOpen },
  { id: "pinned", label: "固定指令", icon: Pin },
  { id: "clipboard", label: "剪贴板", icon: Clipboard },
  { id: "websearch", label: "网页搜索", icon: Globe },
  { id: "data", label: "数据管理", icon: Database },
  { id: "about", label: "关于", icon: Info },
];

type SidebarId = typeof SIDEBAR_ITEMS[number]["id"];

const KEY_MAP: Record<string, string> = {
  " ": "Space", ArrowUp: "Up", ArrowDown: "Down",
  ArrowLeft: "Left", ArrowRight: "Right",
  Insert: "Ins", Delete: "Del", Escape: "Esc",
};

export function Settings({ onBack, onChange }: SettingsProps) {
  const [activeTab, setActiveTab] = useState<SidebarId>("general");
  const [settings, setSettings] = useState<AppSettings>({
    placeholder: "Hi, TidyDesk",
    accent_color: "#7aa2ff",
    theme: "dark",
    opacity: 100,
    shortcut: "Ctrl+Space",
    autostart: false,
    scan_folders: { documents: true, downloads: true, pictures: true, videos: true, music: true },
  });
  const [scanning, setScanning] = useState(false);
  const [recording, setRecording] = useState(false);
  const [shortcutError, setShortcutError] = useState("");
  const [shortcutOk, setShortcutOk] = useState(false);

  // 本地快捷方式
  const [localShortcuts, setLocalShortcuts] = useState<LocalShortcut[]>([]);

  // 固定指令
  const [pinnedCommands, setPinnedCommands] = useState<PinnedCommand[]>([]);

  // 修饰键状态追踪
  const modsRef = useRef({ ctrl: false, alt: false, shift: false, super: false });
  const recordingRef = useRef(false);

  useEffect(() => {
    invoke<AppSettings>("load_settings")
      .then(setSettings)
      .catch(() => {});
    // 从注册表读取实际自启动状态
    invoke<boolean>("get_autostart")
      .then((v) => setSettings((s) => ({ ...s, autostart: v })))
      .catch(() => {});
    loadLocalShortcuts();
    loadPinnedCommands();
  }, []);

  const loadLocalShortcuts = async () => {
    try {
      const shortcuts = await invoke<LocalShortcut[]>("get_local_shortcuts");
      setLocalShortcuts(shortcuts);
    } catch (error) {
      console.error("Failed to load local shortcuts:", error);
    }
  };

  const loadPinnedCommands = async () => {
    try {
      const pinned = await invoke<PinnedCommand[]>("get_pinned_commands");
      setPinnedCommands(pinned);
    } catch (error) {
      console.error("Failed to load pinned commands:", error);
    }
  };

  /** 应用主题和颜色到 CSS 变量 */
  const applyTheme = useCallback((s: AppSettings) => {
    const root = document.documentElement;
    root.style.setProperty("--accent", s.accent_color);
    
    root.classList.remove("theme-dark", "theme-light");
    if (s.theme === "light") root.classList.add("theme-light");
  }, []);

  useEffect(() => { applyTheme(settings); }, [settings, applyTheme]);

  const update = async (patch: Partial<AppSettings>) => {
    console.log("[TidyDesk] update called with patch:", JSON.stringify(patch));
    const next = { ...settings, ...patch };
    console.log("[TidyDesk] next (will save):", JSON.stringify(next));
    setSettings(next);
    if (patch.placeholder !== undefined || patch.shortcut !== undefined) {
      onChange?.({ placeholder: patch.placeholder, shortcut: patch.shortcut });
    }
    applyTheme(next);
    try {
      await invoke("save_settings", { settings: next });
      console.log("[TidyDesk] save_settings OK");
    } catch (e) {
      console.error("[TidyDesk] save_settings FAILED:", e);
    }
  };

  const saveShortcut = async (value: string) => {
    try {
      await invoke<string>("change_shortcut", { shortcut: value });
      await update({ shortcut: value });
      setShortcutOk(true);
      setTimeout(() => setShortcutOk(false), 1500);
      setShortcutError("");
    } catch (err) {
      setShortcutError(`注册失败: ${err}`);
    }
  };

  /** 开始录制快捷键 */
  const startRecording = async () => {
    // 先卸载所有全局快捷键
    try { await invoke("unregister_all_shortcuts"); } catch {}

    setRecording(true);
    setShortcutError("");
    recordingRef.current = true;
    modsRef.current = { ctrl: false, alt: false, shift: false, super: false };

    const isModifier = (key: string) =>
      ["Control", "Alt", "Shift", "Meta"].includes(key);

    const buildShortcut = (): string => {
      const m = modsRef.current;
      const parts: string[] = [];
      if (m.ctrl) parts.push("Ctrl");
      if (m.alt) parts.push("Alt");
      if (m.shift) parts.push("Shift");
      if (m.super) parts.push("Super");
      return parts.join("+");
    };

    /** 有修饰键按下时，拦截 Alt 的系统菜单行为 */
    const onKeyDown = (e: KeyboardEvent) => {
      if (!recordingRef.current) return;

      // 更新修饰键状态
      if (e.key === "Control") modsRef.current.ctrl = true;
      if (e.key === "Alt") modsRef.current.alt = true;
      if (e.key === "Shift") modsRef.current.shift = true;
      if (e.key === "Meta") modsRef.current.super = true;

      // 取消录制
      if (e.key === "Escape" && !isModifier(e.key)) {
        stopRecording(false);
        return;
      }

      // 如果有其他修饰键已按下，拦截 Alt 防止弹出系统菜单
      const m = modsRef.current;
      const otherMod = (m.ctrl || m.shift || m.super) && e.key === "Alt";
      const altPlusOther = m.alt && ["Control", "Shift", "Meta"].includes(e.key);
      if (otherMod || altPlusOther) {
        e.preventDefault();
      }
    };

    /** 非修饰键释放 = 快捷键组合确认 */
    const onKeyUp = (e: KeyboardEvent) => {
      if (!recordingRef.current) return;

      // 更新修饰键状态
      if (e.key === "Control") modsRef.current.ctrl = false;
      if (e.key === "Alt") modsRef.current.alt = false;
      if (e.key === "Shift") modsRef.current.shift = false;
      if (e.key === "Meta") modsRef.current.super = false;

      // 忽略纯修饰键释放
      if (isModifier(e.key)) return;

      const mods = buildShortcut();
      if (!mods) return; // 没有修饰键，忽略

      const key = KEY_MAP[e.key] ?? (e.key.length === 1 ? e.key.toUpperCase() : e.key);
      const shortcut = `${mods}+${key}`;
      stopRecording(true, shortcut);
    };

    // 阻止 Alt 键的默认行为（系统菜单）
    const onAltDown = (e: KeyboardEvent) => {
      if (recordingRef.current && e.key === "Alt") {
        e.preventDefault();
      }
    };

    const stopRecording = (save: boolean, shortcut?: string) => {
      recordingRef.current = false;
      setRecording(false);
      document.removeEventListener("keydown", onKeyDown, true);
      document.removeEventListener("keyup", onKeyUp, true);
      document.removeEventListener("keydown", onAltDown, true);

      if (save && shortcut) {
        saveShortcut(shortcut);
      } else {
        // 取消，恢复原来的快捷键
        invoke("change_shortcut", { shortcut: settings.shortcut }).catch(() => {});
      }
    };

    document.addEventListener("keydown", onKeyDown, true);
    document.addEventListener("keyup", onKeyUp, true);
    document.addEventListener("keydown", onAltDown, true);
  };

  const handleFullScan = async () => {
    setScanning(true);
    try { await invoke("full_scan"); } finally { setScanning(false); }
  };

  const handleResync = async () => {
    setScanning(true);
    try {
      await invoke("resync_all");
    } finally {
      setScanning(false);
    }
  };

  const handleClearHistory = async () => {
    try {
      await invoke("clear_history");
    } catch (error) {
      console.error("Failed to clear history:", error);
    }
  };

  // 本地快捷方式操作
  const addLocalShortcut = async (type: "file" | "folder") => {
    try {
      const selected = await open({
        title: type === "folder" ? "选择文件夹" : "选择文件或应用",
        directory: type === "folder",
        multiple: false,
      });
      if (selected) {
        const path = typeof selected === "string" ? selected : selected;
        const name = path.split(/[\\/]/).pop() || path;
        await invoke("add_local_shortcut", { name, path, shortcutType: type });
        await loadLocalShortcuts();
      }
    } catch (error) {
      console.error("Failed to add local shortcut:", error);
    }
  };

  const deleteLocalShortcut = async (id: number) => {
    try {
      await invoke("delete_local_shortcut", { id });
      await loadLocalShortcuts();
    } catch (error) {
      console.error("Failed to delete local shortcut:", error);
    }
  };

  // 固定指令操作
  const unpinCommand = async (id: number) => {
    try {
      await invoke("unpin_command", { id });
      await loadPinnedCommands();
    } catch (error) {
      console.error("Failed to unpin command:", error);
    }
  };

  return (
    <div className="settings">
      <div className="settings-header">
        <button className="settings-back" onClick={onBack}>
          <ArrowLeft size={18} />
        </button>
        <span className="settings-title">设置</span>
      </div>

      <div className="settings-body">
        {/* 左侧导航 */}
        <div className="settings-sidebar">
          {SIDEBAR_ITEMS.map((item) => (
            <div
              key={item.id}
              className={`settings-nav-item${activeTab === item.id ? " active" : ""}`}
              onClick={() => setActiveTab(item.id)}
            >
              <item.icon size={16} />
              <span>{item.label}</span>
            </div>
          ))}
        </div>

        {/* 右侧内容 */}
        <div className="settings-panel">
          {activeTab === "general" && (
            <div className="settings-section-list">
              {/* 呼出快捷键 */}
              <div className="settings-row">
                <div className="settings-row-text">
                  <div className="settings-row-label">呼出快捷键</div>
                  <div className="settings-row-desc">
                    {shortcutError || (shortcutOk ? "已保存" : "点击右侧按钮后按下新的快捷键组合")}
                  </div>
                </div>
                <div className="settings-row-control">
                  <button
                    className={`settings-key-btn${recording ? " recording" : ""}`}
                    onClick={recording ? () => {
                      recordingRef.current = false;
                      setRecording(false);
                      invoke("change_shortcut", { shortcut: settings.shortcut }).catch(() => {});
                    } : startRecording}
                  >
                    {recording ? "请按下快捷键… 点击取消" : settings.shortcut}
                  </button>
                </div>
              </div>

              {/* 预设快捷键 */}
              <div className="settings-row presets-row">
                <div className="settings-row-text">
                  <div className="settings-row-label">快速选择</div>
                  <div className="settings-row-desc">点击直接应用预设快捷键</div>
                </div>
                <div className="shortcut-presets">
                  {PRESET_SHORTCUTS.map((s) => (
                    <button
                      key={s}
                      className={`settings-preset${settings.shortcut === s ? " active" : ""}`}
                      onClick={() => saveShortcut(s)}
                    >
                      {s}
                    </button>
                  ))}
                </div>
              </div>

              {/* 开机自启动 */}
              <div className="settings-row">
                <div className="settings-row-text">
                  <div className="settings-row-label">开机自启动</div>
                  <div className="settings-row-desc">开机时自动启动 TidyDesk</div>
                </div>
                <div className="settings-row-control">
                  <label className="settings-toggle">
                    <input type="checkbox" checked={settings.autostart}
                      onChange={async (e) => {
                        const v = e.target.checked;
                        await update({ autostart: v });
                        await invoke("set_autostart", { enabled: v });
                      }} />
                    <div className="toggle-track" />
                    <div className="toggle-thumb" />
                  </label>
                </div>
              </div>

              {/* 主题设置 */}
              <div className="settings-row">
                <div className="settings-row-text">
                  <div className="settings-row-label">主题设置</div>
                  <div className="settings-row-desc">选择应用的主题外观</div>
                </div>
                <div className="settings-row-control">
                  <select className="settings-select" value={settings.theme}
                    onChange={(e) => update({ theme: e.target.value })}>
                    <option value="dark">深色</option>
                    <option value="light">浅色</option>
                    <option value="system">跟随系统</option>
                  </select>
                </div>
              </div>

              {/* 主题色 */}
              <div className="settings-row">
                <div className="settings-row-text">
                  <div className="settings-row-label">主题色</div>
                  <div className="settings-row-desc">自定义应用的主色调</div>
                </div>
                <div className="settings-row-control">
                  <div className="settings-colors">
                    {ACCENT_COLORS.map((c) => (
                      <div
                        key={c.value}
                        className={`settings-color-dot${settings.accent_color === c.value ? " selected" : ""}`}
                        style={{ background: c.value }}
                        onClick={() => update({ accent_color: c.value })}
                      />
                    ))}
                  </div>
                </div>
              </div>
            </div>
          )}

          {activeTab === "search" && (
            <div className="settings-section-list">
              <div className="settings-row">
                <div className="settings-row-text">
                  <div className="settings-row-label">搜索框提示文字</div>
                  <div className="settings-row-desc">自定义搜索框的占位提示文字</div>
                </div>
                <div className="settings-row-control">
                  <input className="settings-input" value={settings.placeholder}
                    onChange={(e) => update({ placeholder: e.target.value })}
                    placeholder="Hi, TidyDesk" />
                </div>
              </div>
              <div className="settings-row">
                <div className="settings-row-text">
                  <div className="settings-row-label">扫描文件夹</div>
                  <div className="settings-row-desc">选择要扫描的用户文件夹（桌面始终扫描）</div>
                </div>
              </div>
              {([
                { key: "documents" as const, label: "Documents", desc: "文档" },
                { key: "downloads" as const, label: "Downloads", desc: "下载" },
                { key: "pictures" as const, label: "Pictures", desc: "图片" },
                { key: "videos" as const, label: "Videos", desc: "视频" },
                { key: "music" as const, label: "Music", desc: "音乐" },
              ]).map((folder) => (
                <div key={folder.key} className="settings-row">
                  <div className="settings-row-text">
                    <div className="settings-row-label">{folder.label}</div>
                    <div className="settings-row-desc">{folder.desc}</div>
                  </div>
                  <div className="settings-row-control">
                    <label className="settings-toggle">
                      <input type="checkbox"
                        checked={settings.scan_folders?.[folder.key] ?? true}
                        onChange={(e) => update({
                          scan_folders: { ...settings.scan_folders, [folder.key]: e.target.checked }
                        })}
                      />
                      <div className="toggle-track" />
                      <div className="toggle-thumb" />
                    </label>
                  </div>
                </div>
              ))}
            </div>
          )}

          {activeTab === "shortcuts" && (
            <div className="settings-section-list">
              <div className="settings-row">
                <div className="settings-row-text">
                  <div className="settings-row-label">添加快捷方式</div>
                  <div className="settings-row-desc">添加文件或文件夹到快捷方式列表</div>
                </div>
                <div className="settings-row-control">
                  <div className="settings-btn-group">
                    <button className="settings-btn" onClick={() => addLocalShortcut("file")}>
                      <FolderOpen size={14} />
                      添加文件
                    </button>
                    <button className="settings-btn" onClick={() => addLocalShortcut("folder")}>
                      <FolderOpen size={14} />
                      添加文件夹
                    </button>
                  </div>
                </div>
              </div>

              {localShortcuts.length > 0 && (
                <div className="settings-row">
                  <div className="settings-row-text">
                    <div className="settings-row-label">已添加的快捷方式</div>
                    <div className="settings-row-desc">点击删除按钮移除快捷方式</div>
                  </div>
                  <div className="settings-shortcut-list">
                    {localShortcuts.map((shortcut) => (
                      <div key={shortcut.id} className="settings-shortcut-item">
                        <div className="settings-shortcut-info">
                          <span className="settings-shortcut-name">{shortcut.name}</span>
                          <span className="settings-shortcut-path">{shortcut.path}</span>
                        </div>
                        <button
                          className="settings-btn-icon"
                          onClick={() => shortcut.id && deleteLocalShortcut(shortcut.id)}
                        >
                          <Trash2 size={14} />
                        </button>
                      </div>
                    ))}
                  </div>
                </div>
              )}
            </div>
          )}

          {activeTab === "pinned" && (
            <div className="settings-section-list">
              <div className="settings-row">
                <div className="settings-row-text">
                  <div className="settings-row-label">固定指令</div>
                  <div className="settings-row-desc">在搜索结果中右键点击项目可以固定到顶部</div>
                </div>
              </div>

              {pinnedCommands.length > 0 ? (
                <div className="settings-row">
                  <div className="settings-shortcut-list">
                    {pinnedCommands.map((cmd) => (
                      <div key={cmd.id} className="settings-shortcut-item">
                        <div className="settings-shortcut-info">
                          <span className="settings-shortcut-name">{cmd.name}</span>
                          <span className="settings-shortcut-path">{cmd.path}</span>
                        </div>
                        <button
                          className="settings-btn-icon"
                          onClick={() => cmd.id && unpinCommand(cmd.id)}
                        >
                          <Trash2 size={14} />
                        </button>
                      </div>
                    ))}
                  </div>
                </div>
              ) : (
                <div className="settings-row">
                  <div className="settings-row-text">
                    <div className="settings-row-desc">暂无固定指令，在搜索结果中右键点击项目即可固定</div>
                  </div>
                </div>
              )}
            </div>
          )}

          {activeTab === "clipboard" && (
            <div className="settings-section-list">
              <div className="settings-row">
                <div className="settings-row-text">
                  <div className="settings-row-label">剪贴板历史</div>
                  <div className="settings-row-desc">在搜索框输入"剪贴板"或"clipboard"查看剪贴板历史</div>
                </div>
              </div>
              <div className="settings-row">
                <div className="settings-row-text">
                  <div className="settings-row-label">剪贴板监控</div>
                  <div className="settings-row-desc">自动记录复制的文本内容到历史记录</div>
                </div>
                <div className="settings-row-control">
                  <label className="settings-toggle">
                    <input type="checkbox" checked={true} disabled />
                    <div className="toggle-track" />
                    <div className="toggle-thumb" />
                  </label>
                </div>
              </div>
            </div>
          )}

          {activeTab === "websearch" && (
            <div className="settings-section-list">
              <div className="settings-row">
                <div className="settings-row-text">
                  <div className="settings-row-label">网页搜索引擎</div>
                  <div className="settings-row-desc">在搜索框输入关键词后，选择搜索引擎进行搜索</div>
                </div>
              </div>
              <div className="settings-shortcut-list">
                {DEFAULT_SEARCH_ENGINES.map((engine) => (
                  <div key={engine.id} className="settings-shortcut-item">
                    <div className="settings-shortcut-info">
                      <span className="settings-shortcut-name">{engine.name}</span>
                      <span className="settings-shortcut-path">{engine.url}</span>
                    </div>
                    <label className="settings-toggle">
                      <input type="checkbox" checked={engine.enabled}
                        onChange={(e) => {
                          engine.enabled = e.target.checked;
                          // 强制重新渲染
                          setSettings({...settings});
                        }}
                      />
                      <div className="toggle-track" />
                      <div className="toggle-thumb" />
                    </label>
                  </div>
                ))}
              </div>
            </div>
          )}

          {activeTab === "data" && (
            <div className="settings-section-list">
              <div className="settings-row">
                <div className="settings-row-text">
                  <div className="settings-row-label">重新扫描</div>
                  <div className="settings-row-desc">增量更新应用列表（快，推荐日常使用）</div>
                </div>
                <div className="settings-row-control">
                  <button className="settings-btn" onClick={handleFullScan} disabled={scanning}>
                    <RefreshCw size={14} className={scanning ? "spin" : ""} />
                    {scanning ? "扫描中..." : "增量扫描"}
                  </button>
                </div>
              </div>
              <div className="settings-row">
                <div className="settings-row-text">
                  <div className="settings-row-label">重新同步</div>
                  <div className="settings-row-desc">清空全部数据后重新全量扫描（解决数据损坏或脏数据）</div>
                </div>
                <div className="settings-row-control">
                  <button className="settings-btn" style={{ '--btn-color': '#f59e0b' } as React.CSSProperties} onClick={handleResync} disabled={scanning}>
                    <RefreshCw size={14} className={scanning ? "spin" : ""} />
                    {scanning ? "同步中..." : "清空并重新同步"}
                  </button>
                </div>
              </div>
              <div className="settings-row">
                <div className="settings-row-text">
                  <div className="settings-row-label">清除历史记录</div>
                  <div className="settings-row-desc">清除所有启动频率和最近使用时间，不影响应用列表</div>
                </div>
                <div className="settings-row-control">
                  <button className="settings-btn" onClick={handleClearHistory}>
                    <Trash2 size={14} />
                    清除历史
                  </button>
                </div>
              </div>
              <div className="settings-row">
                <div className="settings-row-text">
                  <div className="settings-row-label">数据目录</div>
                  <div className="settings-row-desc">应用数据存储位置</div>
                </div>
                <div className="settings-row-control">
                  <span className="settings-path">%APPDATA%/com.huixh.tidydesk</span>
                </div>
              </div>
            </div>
          )}

          {activeTab === "about" && (
            <div className="settings-section-list">
              <div className="settings-row">
                <div className="settings-row-text">
                  <div className="settings-row-label">TidyDesk</div>
                  <div className="settings-row-desc">v0.1.0 — 快速启动器</div>
                </div>
              </div>
              <div className="settings-row">
                <div className="settings-row-text">
                  <div className="settings-row-label">技术栈</div>
                  <div className="settings-row-desc">Tauri 2 + React + TypeScript + SQLite</div>
                </div>
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
