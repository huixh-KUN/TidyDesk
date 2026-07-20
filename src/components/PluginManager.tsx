import { useState, useEffect, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  ArrowLeft, Plus, FolderOpen, RefreshCw, Trash2, Edit3,
  Puzzle, ChevronRight, Copy
} from "lucide-react";

interface PluginInfo {
  id: string;
  name: string;
  version: string;
  description: string;
  icon: string | null;
  author: string | null;
  keyword_count: number;
  keywords: { keyword: string; name: string; type: string; action: any }[];
  path: string;
}

interface PluginManagerProps {
  onBack: () => void;
  onKeywordClick?: (keyword: string) => void;
}

export function PluginManager({ onBack, onKeywordClick }: PluginManagerProps) {
  const [plugins, setPlugins] = useState<PluginInfo[]>([]);
  const [loading, setLoading] = useState(true);
  const [pluginDir, setPluginDir] = useState("");
  const [editingPlugin, setEditingPlugin] = useState<PluginInfo | null>(null);
  const [showCreate, setShowCreate] = useState(false);

  // 加载插件列表
  const loadPlugins = useCallback(async () => {
    try {
      setLoading(true);
      const list = await invoke<PluginInfo[]>("get_plugins");
      setPlugins(list);
      const dir = await invoke<string>("get_plugin_dir");
      setPluginDir(dir);
    } catch (error) {
      console.error("Failed to load plugins:", error);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    loadPlugins();
  }, [loadPlugins]);

  // 打开插件目录
  const openPluginDir = async () => {
    try {
      await invoke("execute_plugin_action", {
        actionType: "open_path",
        actionData: { path: pluginDir },
        searchQuery: null,
      });
    } catch (error) {
      console.error("Failed to open plugin dir:", error);
    }
  };

  // 刷新插件列表
  const refreshPlugins = async () => {
    await loadPlugins();
  };

  return (
    <div className="plugin-manager">
      <div className="pm-header">
        <button className="pm-back" onClick={onBack}>
          <ArrowLeft size={16} />
        </button>
        <span className="pm-title">插件管理</span>
        <div className="pm-actions">
          <button className="pm-action-btn" onClick={refreshPlugins} title="刷新">
            <RefreshCw size={14} />
          </button>
          <button className="pm-action-btn" onClick={openPluginDir} title="打开目录">
            <FolderOpen size={14} />
          </button>
          <button className="pm-action-btn primary" onClick={() => setShowCreate(true)} title="新建插件">
            <Plus size={14} />
          </button>
        </div>
      </div>

      <div className="pm-content">
        {/* 插件目录提示 */}
        <div className="pm-dir-hint">
          <FolderOpen size={14} />
          <span>{pluginDir}</span>
        </div>

        {/* 插件列表 */}
        {loading ? (
          <div className="pm-loading">加载中...</div>
        ) : plugins.length === 0 ? (
          <div className="pm-empty">
            <Puzzle size={48} />
            <p>暂无插件</p>
            <button className="pm-btn" onClick={() => setShowCreate(true)}>
              <Plus size={14} />
              创建第一个插件
            </button>
          </div>
        ) : (
          <div className="pm-list">
            {plugins.map((plugin) => (
              <PluginCard
                key={plugin.id}
                plugin={plugin}
                onEdit={() => setEditingPlugin(plugin)}
                onRefresh={loadPlugins}
                onKeywordClick={onKeywordClick}
              />
            ))}
          </div>
        )}

        {/* 新建插件提示 */}
        <div className="pm-help">
          <h4>如何创建插件？</h4>
          <p>在插件目录中创建 JSON 文件：</p>
          <pre>{`{
  "id": "my-plugin",
  "name": "我的插件",
  "version": "1.0.0",
  "keywords": [
    {
      "keyword": "hello",
      "name": "你好",
      "action": {
        "type": "open_url",
        "url": "https://example.com?q={q}"
      }
    }
  ]
}`}</pre>
          <p>支持的动作类型：</p>
          <ul>
            <li><code>open_url</code> - 打开网址（用 {"{q}"} 表示搜索词）</li>
            <li><code>open_path</code> - 打开文件/文件夹</li>
            <li><code>run_command</code> - 运行系统命令</li>
          </ul>
        </div>
      </div>

      {/* 新建/编辑弹窗 */}
      {(showCreate || editingPlugin) && (
        <PluginEditor
          plugin={editingPlugin}
          onClose={() => {
            setShowCreate(false);
            setEditingPlugin(null);
          }}
          onSave={async () => {
            await loadPlugins();
            setShowCreate(false);
            setEditingPlugin(null);
          }}
        />
      )}
    </div>
  );
}

// 插件卡片组件
function PluginCard({ plugin, onEdit, onRefresh, onKeywordClick }: {
  plugin: PluginInfo;
  onEdit: () => void;
  onRefresh: () => void;
  onKeywordClick?: (keyword: string) => void;
}) {
  const [expanded, setExpanded] = useState(false);

  // 删除插件
  const deletePlugin = async () => {
    if (!confirm(`确定删除插件 "${plugin.name}"？`)) return;
    try {
      // 删除插件文件
      const isDir = plugin.path.endsWith(plugin.id);
      if (isDir) {
        // 目录式插件
        await invoke("execute_plugin_action", {
          actionType: "run_command",
          actionData: { command: "powershell", args: ["-Command", `Remove-Item -Path "${plugin.path}" -Recurse -Force`] },
          searchQuery: null,
        });
      } else {
        // 单文件插件
        await invoke("execute_plugin_action", {
          actionType: "run_command",
          actionData: { command: "powershell", args: ["-Command", `Remove-Item -Path "${plugin.path}\\${plugin.id}.json" -Force`] },
          searchQuery: null,
        });
      }
      await onRefresh();
    } catch (error) {
      console.error("Failed to delete plugin:", error);
    }
  };

  return (
    <div className={`pm-card ${expanded ? 'expanded' : ''}`}>
      <div className="pm-card-header" onClick={() => setExpanded(!expanded)}>
        <div className="pm-card-icon">
          <Puzzle size={20} />
        </div>
        <div className="pm-card-info">
          <div className="pm-card-name">{plugin.name}</div>
          <div className="pm-card-desc">{plugin.description || plugin.id}</div>
        </div>
        <div className="pm-card-meta">
          <span className="pm-card-version">v{plugin.version}</span>
          <span className="pm-card-count">{plugin.keyword_count} 个命令</span>
        </div>
        <ChevronRight size={16} className="pm-card-arrow" />
      </div>

      {expanded && (
        <div className="pm-card-detail">
          {/* 关键词列表 */}
          <div className="pm-keywords">
            {plugin.keywords.map((kw, i) => (
              <div key={i} className="pm-keyword" onClick={() => {
                if (onKeywordClick) {
                  onKeywordClick(kw.keyword);
                }
              }}>
                <span className="pm-keyword-cmd">{kw.keyword}</span>
                <span className="pm-keyword-name">{kw.name}</span>
                <span className="pm-keyword-type">{kw.type}</span>
              </div>
            ))}
          </div>

          {/* 操作按钮 */}
          <div className="pm-card-actions">
            <button className="pm-btn small" onClick={onEdit}>
              <Edit3 size={12} />
              编辑
            </button>
            <button className="pm-btn small" onClick={() => {
              navigator.clipboard.writeText(JSON.stringify(plugin, null, 2));
            }}>
              <Copy size={12} />
              复制信息
            </button>
            <button className="pm-btn small danger" onClick={deletePlugin}>
              <Trash2 size={12} />
              删除
            </button>
          </div>
        </div>
      )}
    </div>
  );
}

// 插件编辑器
function PluginEditor({ plugin, onClose, onSave }: {
  plugin: PluginInfo | null;
  onClose: () => void;
  onSave: () => void;
}) {
  const [json, setJson] = useState("");

  useEffect(() => {
    if (plugin) {
      // 编辑现有插件
      setJson(JSON.stringify({
        id: plugin.id,
        name: plugin.name,
        version: plugin.version,
        description: plugin.description,
        author: plugin.author,
        keywords: plugin.keywords.map(k => ({
          keyword: k.keyword,
          name: k.name,
          action: { type: "open_url", url: "https://example.com?q={q}" }
        }))
      }, null, 2));
    } else {
      // 新建插件
      setJson(JSON.stringify({
        id: "my-plugin",
        name: "我的插件",
        version: "1.0.0",
        description: "插件描述",
        keywords: [
          {
            keyword: "hello",
            name: "你好",
            action: { type: "open_url", url: "https://example.com?q={q}" }
          }
        ]
      }, null, 2));
    }
  }, [plugin]);

  const handleSave = async () => {
    try {
      const data = JSON.parse(json);
      if (!data.id || !data.name) {
        alert("必须包含 id 和 name 字段");
        return;
      }
      // TODO: 保存到文件
      await onSave();
    } catch (error) {
      alert("JSON 格式错误: " + error);
    }
  };

  return (
    <div className="pm-modal-overlay" onClick={onClose}>
      <div className="pm-modal" onClick={e => e.stopPropagation()}>
        <div className="pm-modal-header">
          <h3>{plugin ? "编辑插件" : "新建插件"}</h3>
          <button className="pm-modal-close" onClick={onClose}>✕</button>
        </div>
        <div className="pm-modal-content">
          <textarea
            value={json}
            onChange={e => setJson(e.target.value)}
            placeholder="输入 JSON..."
            spellCheck={false}
          />
        </div>
        <div className="pm-modal-footer">
          <button className="pm-btn" onClick={onClose}>取消</button>
          <button className="pm-btn primary" onClick={handleSave}>保存</button>
        </div>
      </div>
    </div>
  );
}








