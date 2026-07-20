import { useEffect, useRef, useState, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { ArrowLeft, Loader2, ExternalLink } from "lucide-react";

interface PluginViewProps {
  pluginId: string;
  mainFile: string;
  searchQuery: string;
  onBack: () => void;
}

export function PluginView({ pluginId, mainFile, searchQuery, onBack }: PluginViewProps) {
  const iframeRef = useRef<HTMLIFrameElement>(null);
  const [loading, setLoading] = useState(true);
  const [src, setSrc] = useState<string>("");
  const [html, setHtml] = useState<string>("");

  // 处理来自插件的消息
  useEffect(() => {
    const handleMessage = async (e: MessageEvent) => {
      if (!e.data || typeof e.data.type !== 'string') return;
      
      const { type, ...data } = e.data;
      
      try {
        switch (type) {
          // 窗口控制
          case 'tidydesk:window:hide':
            await getCurrentWindow().hide();
            break;
          case 'tidydesk:window:show':
            await getCurrentWindow().show();
            break;
          case 'tidydesk:window:setHeight':
            await getCurrentWindow().setSize({ type: "Logical", width: 680, height: data.height } as any);
            break;
          case 'tidydesk:window:setSize':
            await getCurrentWindow().setSize({ type: "Logical", width: data.width, height: data.height } as any);
            break;
          
          // 剪贴板操作
          case 'tidydesk:clipboard:writeText':
            await navigator.clipboard.writeText(data.text);
            break;
          case 'tidydesk:clipboard:writeFilePath':
            await invoke("copy_file_to_clipboard", { filePath: data.path });
            break;
          case 'tidydesk:clipboard:writeImage':
            await invoke("copy_image_to_clipboard", { imageData: data.imageData });
            break;
          
          // 系统操作
          case 'tidydesk:shell:openUrl':
            await invoke("execute_plugin_action", {
              actionType: "open_url",
              actionData: { url: data.url },
              searchQuery: null,
            });
            break;
          case 'tidydesk:shell:openPath':
            await invoke("execute_plugin_action", {
              actionType: "open_path",
              actionData: { path: data.path },
              searchQuery: null,
            });
            break;
          case 'tidydesk:shell:showItemInFolder':
            await invoke("execute_plugin_action", {
              actionType: "show_in_folder",
              actionData: { path: data.path },
              searchQuery: null,
            });
            break;
          case 'tidydesk:shell:trashItem':
            await invoke("execute_plugin_action", {
              actionType: "trash_item",
              actionData: { path: data.path },
              searchQuery: null,
            });
            break;
          
          // 输入控制
          case 'tidydesk:input:pasteText':
            await invoke("paste_text_to_active_window", { text: data.text });
            break;
          case 'tidydesk:input:typeString':
            await invoke("type_string_to_active_window", { text: data.text });
            break;
          
          // 子输入框
          case 'tidydesk:subInput:set':
            if (iframeRef.current) {
              iframeRef.current.contentWindow?.postMessage({
                type: 'tidydesk:subInput:set',
                options: data.options
              }, '*');
            }
            break;
          case 'tidydesk:subInput:remove':
            if (iframeRef.current) {
              iframeRef.current.contentWindow?.postMessage({
                type: 'tidydesk:subInput:remove'
              }, '*');
            }
            break;
          case 'tidydesk:subInput:setValue':
            if (iframeRef.current) {
              iframeRef.current.contentWindow?.postMessage({
                type: 'tidydesk:subInput:setValue',
                value: data.value
              }, '*');
            }
            break;
          case 'tidydesk:subInput:focus':
            if (iframeRef.current) {
              iframeRef.current.contentWindow?.postMessage({
                type: 'tidydesk:subInput:focus'
              }, '*');
            }
            break;
          case 'tidydesk:subInput:blur':
            if (iframeRef.current) {
              iframeRef.current.contentWindow?.postMessage({
                type: 'tidydesk:subInput:blur'
              }, '*');
            }
            break;
          
          // 数据存储
          case 'tidydesk:storage:get':
            const storageResult = await invoke("plugin_storage_get", { 
              pluginId, 
              key: data.key 
            });
            if (iframeRef.current) {
              iframeRef.current.contentWindow?.postMessage({
                type: 'tidydesk:storage:result',
                key: data.key,
                value: storageResult
              }, '*');
            }
            break;
          case 'tidydesk:storage:set':
            await invoke("plugin_storage_set", { 
              pluginId, 
              key: data.key, 
              value: data.value 
            });
            break;
          case 'tidydesk:storage:remove':
            await invoke("plugin_storage_remove", { 
              pluginId, 
              key: data.key 
            });
            break;
          
          // 数据库操作
          case 'tidydesk:db:get':
            const dbResult = await invoke("plugin_db_get", { 
              pluginId, 
              key: data.key 
            });
            if (iframeRef.current) {
              iframeRef.current.contentWindow?.postMessage({
                type: 'tidydesk:db:result',
                key: data.key,
                value: dbResult
              }, '*');
            }
            break;
          case 'tidydesk:db:put':
            await invoke("plugin_db_put", { 
              pluginId, 
              key: data.key, 
              value: data.value 
            });
            break;
          case 'tidydesk:db:remove':
            await invoke("plugin_db_remove", { 
              pluginId, 
              key: data.key 
            });
            break;
          
          // 系统信息
          case 'tidydesk:system:getUser':
            const userInfo = await invoke("get_user_info");
            if (iframeRef.current) {
              iframeRef.current.contentWindow?.postMessage({
                type: 'tidydesk:system:userResult',
                user: userInfo
              }, '*');
            }
            break;
          case 'tidydesk:system:getAppVersion':
            const version = await invoke("get_app_version");
            if (iframeRef.current) {
              iframeRef.current.contentWindow?.postMessage({
                type: 'tidydesk:system:appVersionResult',
                version: version
              }, '*');
            }
            break;
          case 'tidydesk:system:getPlatform':
            const platform = await invoke("get_platform");
            if (iframeRef.current) {
              iframeRef.current.contentWindow?.postMessage({
                type: 'tidydesk:system:platformResult',
                platform: platform
              }, '*');
            }
            break;
          
          // 屏幕操作
          case 'tidydesk:screen:capture':
            const screenshot = await invoke("capture_screen");
            if (iframeRef.current) {
              iframeRef.current.contentWindow?.postMessage({
                type: 'tidydesk:screen:captureResult',
                imageData: screenshot
              }, '*');
            }
            break;
          
          // 通知
          case 'tidydesk:notification:show':
            await invoke("show_notification", {
              title: data.title,
              body: data.body,
              icon: data.icon
            });
            break;
          
          // 退出
          case 'tidydesk:exit':
            onBack();
            break;
        }
      } catch (err) {
        console.error("Plugin action error:", err);
      }
    };

    window.addEventListener('message', handleMessage);
    return () => window.removeEventListener('message', handleMessage);
  }, [onBack, pluginId]);

  // 加载插件 HTML 并注入 API
  useEffect(() => {
    const loadPlugin = async () => {
      try {
        setLoading(true);
        
        // 获取插件 HTML
        const rawHtml = await invoke<string>("get_plugin_html", {
          pluginId,
          mainFile,
        });

        // 获取插件路径
        const pluginPath = await invoke<string>("get_plugin_path", { pluginId });
        const basePath = `file:///${pluginPath.replace(/\\/g, '/')}/`;
        
        // API 注入脚本 - TidyDesk 自主设计
        const apiScript = `
<script>
window.__tidydesk_ready = [];
window.__tidydesk_input = [];
window.__tidydesk_subInput = [];

window.tidydesk = {
  searchQuery: ${JSON.stringify(searchQuery)},
  
  // 窗口控制模块
  window: {
    hide: () => window.parent.postMessage({type:'tidydesk:window:hide'}, '*'),
    show: () => window.parent.postMessage({type:'tidydesk:window:show'}, '*'),
    setHeight: (h) => window.parent.postMessage({type:'tidydesk:window:setHeight',height:h}, '*'),
    setSize: (w, h) => window.parent.postMessage({type:'tidydesk:window:setSize',width:w,height:h}, '*'),
    setWidth: (w) => window.parent.postMessage({type:'tidydesk:window:setSize',width:w,height:680}, '*'),
    outPlugin: () => window.parent.postMessage({type:'tidydesk:exit'}, '*'),
  },
  
  // 剪贴板模块
  clipboard: {
    writeText: (t) => { window.parent.postMessage({type:'tidydesk:clipboard:writeText',text:t}, '*'); return Promise.resolve(); },
    readText: () => Promise.resolve(''),
    writeFilePath: (p) => { window.parent.postMessage({type:'tidydesk:clipboard:writeFilePath',path:p}, '*'); return Promise.resolve(); },
    writeImage: (i) => { window.parent.postMessage({type:'tidydesk:clipboard:writeImage',imageData:i}, '*'); return Promise.resolve(); },
  },
  
  // 数据存储模块
  storage: {
    get: (k) => { window.parent.postMessage({type:'tidydesk:storage:get',key:k}, '*'); },
    set: (k, v) => { window.parent.postMessage({type:'tidydesk:storage:set',key:k,value:v}, '*'); },
    remove: (k) => { window.parent.postMessage({type:'tidydesk:storage:remove',key:k}, '*'); },
    db: {
      get: (k) => { window.parent.postMessage({type:'tidydesk:db:get',key:k}, '*'); },
      put: (k, v) => { window.parent.postMessage({type:'tidydesk:db:put',key:k,value:v}, '*'); },
      remove: (k) => { window.parent.postMessage({type:'tidydesk:db:remove',key:k}, '*'); },
    },
  },
  
  // 系统操作模块
  shell: {
    openUrl: (u) => window.parent.postMessage({type:'tidydesk:shell:openUrl',url:u}, '*'),
    openPath: (p) => window.parent.postMessage({type:'tidydesk:shell:openPath',path:p}, '*'),
    showItemInFolder: (p) => window.parent.postMessage({type:'tidydesk:shell:showItemInFolder',path:p}, '*'),
    trashItem: (p) => { window.parent.postMessage({type:'tidydesk:shell:trashItem',path:p}, '*'); return Promise.resolve(); },
  },
  
  // 输入控制模块
  input: {
    pasteText: (t) => { window.parent.postMessage({type:'tidydesk:input:pasteText',text:t}, '*'); },
    typeString: (t) => { window.parent.postMessage({type:'tidydesk:input:typeString',text:t}, '*'); },
  },
  
  // 子输入框模块
  subInput: {
    set: (options) => { window.parent.postMessage({type:'tidydesk:subInput:set',options:options}, '*'); },
    remove: () => { window.parent.postMessage({type:'tidydesk:subInput:remove'}, '*'); },
    getValue: () => { /* 需要从父窗口获取 */ },
    setValue: (v) => { window.parent.postMessage({type:'tidydesk:subInput:setValue',value:v}, '*'); },
    focus: () => { window.parent.postMessage({type:'tidydesk:subInput:focus'}, '*'); },
    blur: () => { window.parent.postMessage({type:'tidydesk:subInput:blur'}, '*'); },
  },
  
  // 系统信息模块
  system: {
    getUser: () => { window.parent.postMessage({type:'tidydesk:system:getUser'}, '*'); },
    getAppVersion: () => { window.parent.postMessage({type:'tidydesk:system:getAppVersion'}, '*'); },
    getPlatform: () => { window.parent.postMessage({type:'tidydesk:system:getPlatform'}, '*'); },
  },
  
  // 屏幕操作模块
  screen: {
    capture: () => { window.parent.postMessage({type:'tidydesk:screen:capture'}, '*'); },
  },
  
  // 通知模块
  notification: {
    show: (options) => { window.parent.postMessage({type:'tidydesk:notification:show',title:options.title,body:options.body,icon:options.icon}, '*'); },
    info: (message) => { window.parent.postMessage({type:'tidydesk:notification:show',title:'信息',body:message}, '*'); },
    success: (message) => { window.parent.postMessage({type:'tidydesk:notification:show',title:'成功',body:message}, '*'); },
    warning: (message) => { window.parent.postMessage({type:'tidydesk:notification:show',title:'警告',body:message}, '*'); },
    error: (message) => { window.parent.postMessage({type:'tidydesk:notification:show',title:'错误',body:message}, '*'); },
  },
  
  // 事件系统
  events: {
    onPluginEnter: (cb) => { if(typeof cb==='function') window.__tidydesk_ready.push(cb); },
    onPluginOut: (cb) => { if(typeof cb==='function') window.__tidydesk_pluginOut = cb; },
    onInputChange: (cb) => { if(typeof cb==='function') window.__tidydesk_input.push(cb); },
  },
  
  // 退出
  exit: () => window.parent.postMessage({type:'tidydesk:exit'}, '*'),
};

// 触发 onReady
function triggerReady() {
  window.__tidydesk_ready.forEach(function(cb) { try { cb(); } catch(e) { console.error(e); } });
}

if (document.readyState === 'complete') {
  setTimeout(triggerReady, 10);
} else {
  window.addEventListener('load', function() { setTimeout(triggerReady, 10); });
  // 兜底：DOMContentLoaded 也触发一次
  document.addEventListener('DOMContentLoaded', function() { setTimeout(triggerReady, 50); });
}
</script>
`;

        // 注入主题样式
        const themeCSS = `<style>
:root {
  --bg: #1c1c1e;
  --bg-card: #1c1c1e;
  --bg-input: rgba(255,255,255,0.04);
  --border: rgba(255,255,255,0.08);
  --text-primary: #f5f5f7;
  --text-secondary: rgba(255,255,255,0.55);
  --text-muted: rgba(255,255,255,0.35);
  --text-dim: rgba(255,255,255,0.4);
  --accent: #7aa2ff;
  --hover-bg: rgba(255,255,255,0.05);
}
body { margin: 0; padding: 16px 18px; background: var(--bg); color: var(--text-primary); font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif; }
</style>`;

        // 构建完整 HTML
        let html = rawHtml;
        
        // 确保有 head 标签
        if (!html.includes('<head>') && !html.includes('<HEAD>')) {
          html = '<html><head></head>' + html.replace(/<html>/i, '');
        }
        
        // 在 head 开始处注入 API 脚本和主题
        html = html.replace(/<head>/i, '<head>' + apiScript + themeCSS + '<base href="' + basePath + '">');
        
        // 创建 blob URL
        const blob = new Blob([html], { type: 'text/html; charset=utf-8' });
        const url = URL.createObjectURL(blob);
        
        setHtml(html); // 存储 HTML 用于分离
        setSrc(url);
        setLoading(false);
        
        // 清理
        return () => URL.revokeObjectURL(url);
      } catch (error) {
        console.error("Failed to load plugin:", error);
        setLoading(false);
      }
    };
    
    loadPlugin();
  }, [pluginId, mainFile, searchQuery]);

  // 分离插件到新窗口
  const handleDetach = useCallback(async () => {
    console.log("[PluginView] handleDetach called, html length:", html?.length);
    if (!html) {
      console.error("[PluginView] html is empty, cannot detach");
      return;
    }
    
    try {
      console.log("[PluginView] Starting detach...");
      const { WebviewWindow } = await import("@tauri-apps/api/window");
      
      // 写临时文件
      console.log("[PluginView] Writing temp file for plugin:", pluginId);
      const filePath = await invoke<string>("write_plugin_temp_file", {
        pluginId,
        html,
      });
      console.log("[PluginView] Temp file written to:", filePath);
      
      // 用 file:// 协议
      const fileUrl = "file:///" + filePath.replace(/\\/g, "/");
      console.log("[PluginView] File URL:", fileUrl);
      
      console.log("[PluginView] Creating new window...");
      const label = "plugin-" + pluginId + "-" + Date.now();
      const newWindow = new WebviewWindow(label, {
        url: fileUrl,
        title: "插件 - " + pluginId,
        width: 500,
        height: 600,
        center: true,
        resizable: true,
      });
      
      // 等待窗口创建完成
      await new Promise<void>((resolve, reject) => {
        newWindow.once('tauri://created', () => {
          console.log("[PluginView] Window created event fired");
          resolve();
        });
        newWindow.once('tauri://error', (e) => {
          console.error("[PluginView] Window creation error:", e);
          reject(e);
        });
      });
      
      // 显示窗口并获得焦点
      await newWindow.show();
      await newWindow.setFocus();
      console.log("[PluginView] Window shown and focused");
      
      onBack();
    } catch (error) {
      console.error("[PluginView] Failed to detach plugin:", error);
    }
  }, [html, pluginId, onBack]);

  // 监听 Ctrl+D 快捷键
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.ctrlKey && e.key === 'd') {
        e.preventDefault();
        handleDetach();
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [handleDetach]);

  return (
    <div className="plugin-view">
      <div className="plugin-header">
        <button onClick={onBack} className="plugin-back">
          <ArrowLeft size={16} />
          <span>返回</span>
        </button>
        <div className="plugin-title">
          {pluginId}
        </div>
        <div className="plugin-header-actions">
          <button onClick={handleDetach} className="plugin-detach" title="分离插件 (Ctrl+D)">
            <ExternalLink size={16} />
          </button>
        </div>
      </div>
      
      {loading && (
        <div className="plugin-loading">
          <Loader2 size={24} className="animate-spin" />
          <span>加载中...</span>
        </div>
      )}
      
      {src && (
        <iframe
          ref={iframeRef}
          src={src}
          className="plugin-iframe"
          style={{ display: loading ? 'none' : 'block' }}
          onLoad={() => setLoading(false)}
          sandbox="allow-scripts allow-same-origin allow-popups allow-forms"
        />
      )}
    </div>
  );
}

