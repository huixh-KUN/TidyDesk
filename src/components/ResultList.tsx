import { useEffect, useRef, useState, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  AppWindow, Folder, FileText, Terminal, Pin, PinOff,
  Power, RotateCcw, Lock, Moon, LogOut, FolderOpen, Sliders,
  ClipboardList, Calculator, Globe, Gauge, HardDrive, Monitor,
  Palette, Wifi, Bluetooth, User, Clock, Volume2, Battery, Shield, Zap,
  FileImage, FileVideo, FileAudio, FileCode, FileArchive,
  FileSpreadsheet, Puzzle,
} from "lucide-react";
import type { SearchItem } from "../hooks/useSearch";

interface ResultListProps {
  results: SearchItem[];
  selectedIndex: number;
  onLaunch: (item: SearchItem) => void;
  pinnedIds?: Set<number>;
  pinnedPaths?: Set<string>;
  onPin?: (item: SearchItem) => void;
  onUnpin?: (item: SearchItem) => void;
}

/** 根据设置项名称返回更具体的图标 */
function settingsIcon(name: string): React.ComponentType<{ size?: number; strokeWidth?: number }> {
  const n = name.toLowerCase();
  if (n.includes("蓝牙")) return Bluetooth;
  if (n.includes("wifi") || n.includes("wlan") || n.includes("网络") || n.includes("internet")) return Wifi;
  if (n.includes("显示") || n.includes("屏幕")) return Monitor;
  if (n.includes("声音") || n.includes("音频") || n.includes("音量")) return Volume2;
  if (n.includes("电源") || n.includes("电池") || n.includes("睡眠")) return Battery;
  if (n.includes("存储") || n.includes("磁盘")) return HardDrive;
  if (n.includes("个性化") || n.includes("主题") || n.includes("背景") || n.includes("颜色")) return Palette;
  if (n.includes("隐私") || n.includes("安全")) return Shield;
  if (n.includes("账户") || n.includes("用户") || n.includes("家庭")) return User;
  if (n.includes("时间") || n.includes("日期") || n.includes("时钟")) return Clock;
  if (n.includes("性能") || n.includes("游戏")) return Gauge;
  if (n.includes("通知")) return Zap;
  if (n.includes("键盘") || n.includes("输入")) return Terminal;
  return Sliders;
}

/** 根据系统命令ID返回图标 */
function systemCommandIcon(path: string): React.ComponentType<{ size?: number; strokeWidth?: number }> {
  const cmd = path.replace("tidydesk://system/", "");
  switch (cmd) {
    case "shutdown": return Power;
    case "reboot": return RotateCcw;
    case "lock": return Lock;
    case "hibernate": return Moon;
    case "sleep": return Moon;
    case "logout": return LogOut;
    case "terminal": return Terminal;
    case "folder": return FolderOpen;
    default: return AppWindow;
  }
}

function fallbackIcon(item: SearchItem): React.ComponentType<{ size?: number; strokeWidth?: number }> {
  // 插件
  if (item.source === "plugin") return Puzzle;
  // 系统命令
  if (item.source === "builtin" && item.path.startsWith("tidydesk://system/")) {
    return systemCommandIcon(item.path);
  }
  // 设置项
  if (item.source === "settings") return settingsIcon(item.name);
  // 剪贴板
  if (item.source === "builtin" && item.path === "tidydesk://clipboard") return ClipboardList;
  // 计算器
  if (item.source === "builtin" && item.path === "tidydesk://calc") return Calculator;
  // 网页搜索
  if (item.source === "builtin" && item.path.startsWith("tidydesk://websearch/")) return Globe;
  // TidyDesk 设置
  if (item.source === "builtin" && item.path === "tidydesk://settings") return Sliders;
  // 应用
  if (item.source === "start_menu" || item.source === "registry") return AppWindow;
  // CLI
  if (item.source === "path") return Terminal;
  // 文件扫描结果 - 根据扩展名返回不同图标
  if (item.source === "file_scan") {
    if (item.item_type === "directory") return FolderOpen;
    return fileIcon(item.name);
  }
  // 文件夹
  if (item.item_type === "directory") return Folder;
  // 文件
  return FileText;
}

/** 根据文件扩展名返回更具体的图标 */
function fileIcon(name: string): React.ComponentType<{ size?: number; strokeWidth?: number }> {
  const ext = name.split('.').pop()?.toLowerCase() || '';
  // 图片
  if (['jpg', 'jpeg', 'png', 'gif', 'bmp', 'svg', 'webp', 'ico'].includes(ext)) return FileImage;
  // 视频
  if (['mp4', 'avi', 'mkv', 'mov', 'wmv', 'flv', 'webm'].includes(ext)) return FileVideo;
  // 音频
  if (['mp3', 'wav', 'flac', 'aac', 'ogg', 'wma', 'm4a'].includes(ext)) return FileAudio;
  // PDF
  if (ext === 'pdf') return FileText;
  // 代码
  if (['js', 'ts', 'jsx', 'tsx', 'py', 'rs', 'go', 'java', 'c', 'cpp', 'h', 'css', 'html', 'json', 'xml', 'yaml', 'yml', 'toml', 'md', 'sh', 'bat', 'ps1'].includes(ext)) return FileCode;
  // 压缩包
  if (['zip', 'rar', '7z', 'tar', 'gz', 'bz2', 'xz'].includes(ext)) return FileArchive;
  // 文档
  if (['doc', 'docx', 'txt', 'rtf', 'odt'].includes(ext)) return FileText;
  // 表格
  if (['xls', 'xlsx', 'csv', 'ods'].includes(ext)) return FileSpreadsheet;
  // 演示文稿
  if (['ppt', 'pptx', 'odp'].includes(ext)) return FileText; // presentation files
  // 默认
  return FileText;
}

function tagFor(item: SearchItem): string {
  if (item.source === "pinned") return "📌";
  if (item.source === "plugin") return "插件";
  if (item.source === "builtin") {
    if (item.path === "tidydesk://clipboard") return "剪贴板";
    if (item.path === "tidydesk://calc") return "计算";
    if (item.path === "tidydesk://settings") return "设置";
    if (item.path.startsWith("tidydesk://system/")) return "系统";
    if (item.path.startsWith("tidydesk://websearch/")) return "搜索";
    return "工具";
  }
  if (item.source === "settings") return "设置";
  if (item.source === "start_menu") return "APP";
  if (item.source === "registry") return "APP";
  if (item.source === "path") return "CLI";
  if (item.source === "file_scan") return item.item_type === "directory" ? "文件夹" : "文件";
  if (item.item_type === "directory") return "DIR";
  return "FILE";
}

const iconMemCache = new Map<string, string>();

function useIcon(path: string | undefined | null, source: string, iconPath?: string | null) {
  const [url, setUrl] = useState<string | null>(() => {
    // 如果有预设的图标URL（如favicon），直接使用
    if (iconPath && iconPath.startsWith("http")) return iconPath;
    return path ? iconMemCache.get(path) ?? null : null;
  });

  useEffect(() => {
    // 如果有预设的图标URL，直接使用
    if (iconPath && iconPath.startsWith("http")) {
      setUrl(iconPath);
      return;
    }
    // 内置项（系统命令、计算器等）不需要提取图标
    if (!path || source === "builtin" || source === "settings") return;
    const cached = iconMemCache.get(path);
    if (cached) { setUrl(cached); return; }
    let cancelled = false;
    invoke<string>("get_icon", { path })
      .then((data) => {
        if (cancelled) return;
        iconMemCache.set(path, data);
        setUrl(data);
      })
      .catch(() => { /* keep fallback */ });
    return () => { cancelled = true; };
  }, [path, source, iconPath]);
  return url;
}

interface ContextMenuState {
  visible: boolean;
  x: number;
  y: number;
  item: SearchItem | null;
}

function ResultItem({ item, selected, onLaunch, itemRef, onContextMenu }: {
  item: SearchItem;
  selected: boolean;
  onLaunch: (item: SearchItem) => void;
  itemRef: (el: HTMLDivElement | null) => void;
  onContextMenu: (e: React.MouseEvent, item: SearchItem) => void;
}) {
  
  const Fallback = fallbackIcon(item);
  const iconUrl = useIcon(item.path, item.source, item.icon_path);
  return (
    <div
      ref={itemRef}
      className={`result-item${selected ? " selected" : ""}`}
      data-source={item.source}
      data-type={item.item_type}
      data-path={item.path}
      onClick={() => onLaunch(item)}
      onContextMenu={(e) => onContextMenu(e, item)}
    >
      <div className="result-icon-wrap">
        {iconUrl ? <img src={iconUrl} alt="" /> : <Fallback size={20} strokeWidth={2} />}
      </div>
      <div className="result-body">
        <div className="result-name">{item.name}</div>
        {item.path && <div className="result-path">{item.path}</div>}
      </div>
      <div className="result-tag">{tagFor(item)}</div>
    </div>
  );
}

export function ResultList({ results, selectedIndex, onLaunch, pinnedIds, pinnedPaths, onPin, onUnpin }: ResultListProps) {
  
  const scrollRef = useRef<HTMLDivElement | null>(null);
  const itemRefs = useRef<Array<HTMLDivElement | null>>([]);
  const [contextMenu, setContextMenu] = useState<ContextMenuState>({ visible: false, x: 0, y: 0, item: null });

  useEffect(() => {
    const el = itemRefs.current[selectedIndex];
    if (el) el.scrollIntoView({ block: "nearest" });
  }, [selectedIndex]);

  // 点击其他地方关闭右键菜单
  useEffect(() => {
    if (!contextMenu.visible) return;
    const handler = () => setContextMenu(prev => ({ ...prev, visible: false }));
    document.addEventListener("click", handler);
    return () => document.removeEventListener("click", handler);
  }, [contextMenu.visible]);

  const handleContextMenu = useCallback((e: React.MouseEvent, item: SearchItem) => {
    e.preventDefault();
    e.stopPropagation();
    const menuH = 40;
    const viewH = window.innerHeight;
    let y = e.clientY;
    if (y + menuH > viewH) {
      y = Math.max(0, e.clientY - menuH);
    }
    setContextMenu({ visible: true, x: e.clientX, y, item });
  }, []);

  const handlePin = useCallback(() => {
    if (contextMenu.item && onPin) {
      onPin(contextMenu.item);
    }
    setContextMenu(prev => ({ ...prev, visible: false }));
  }, [contextMenu.item, onPin]);

  const handleUnpin = useCallback(() => {
    if (contextMenu.item && onUnpin) {
      onUnpin(contextMenu.item);
    }
    setContextMenu(prev => ({ ...prev, visible: false }));
  }, [contextMenu.item, onUnpin]);

  if (results.length === 0) {
    return <div className="list-empty">没有找到匹配的结果</div>;
  }

  // 找到固定项和非固定项的分界
  const firstNonPinnedIndex = results.findIndex(r => r.source !== "pinned");
  const hasPinned = firstNonPinnedIndex > 0;


  return (
    <>
      <div className="result-scroll" ref={scrollRef}>
        {results.map((item, index) => (
          <>
            {/* 分隔线：固定项和非固定项之间 */}
            {index === firstNonPinnedIndex && hasPinned && (
              <div className="list-divider" key="divider">
                <span>最近使用</span>
              </div>
            )}
            <ResultItem
              key={item.id ?? index}
              item={item}
              selected={index === selectedIndex}
              onLaunch={onLaunch}
              itemRef={(el) => { itemRefs.current[index] = el; }}
              onContextMenu={handleContextMenu}
            />
          </>
        ))}
      </div>

      {/* 右键菜单 */}
      {contextMenu.visible && contextMenu.item && (
        <div
          className="context-menu"
          style={{ left: contextMenu.x, top: contextMenu.y }}
          onClick={(e) => e.stopPropagation()}
        >
          {pinnedPaths?.has(contextMenu.item.path) || pinnedIds?.has(contextMenu.item.id) ? (
            <button className="context-menu-item" onClick={handleUnpin}>
              <PinOff size={14} />
              <span>取消置顶</span>
            </button>
          ) : (
            <button className="context-menu-item" onClick={handlePin}>
              <Pin size={14} />
              <span>置顶</span>
            </button>
          )}
        </div>
      )}
    </>
  );
}
