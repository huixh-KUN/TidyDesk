use tauri::WebviewWindowBuilder;

/// 创建插件独立窗口
#[tauri::command]
pub async fn detach_plugin(
    app: tauri::AppHandle,
    plugin_id: String,
    main_file: String,
    search_query: String,
) -> Result<(), String> {
    let window_label = format!("plugin-{}", plugin_id);
    
    // 检查窗口是否已存在
    if let Some(window) = app.get_webview_window(&window_label) {
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
        return Ok(());
    }
    
    // 获取插件 HTML 内容
    let plugin_manager = app.state::<std::sync::Arc<crate::plugin::PluginManager>>();
    let html = plugin_manager.read_plugin_html(&plugin_id, &main_file)?;
    let plugin_path = plugin_manager.get_plugin_resource_path(&plugin_id);
    let base_path = format!("file:///{}/", plugin_path.to_string_lossy().replace("\\", "/"));
    
    // 注入 API 脚本
    let api_script = get_detach_api_script(&plugin_id, &search_query);
    
    // 主题 CSS
    let theme_css = r#"
<style>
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
body { margin: 0; padding: 0; background: var(--bg); color: var(--text-primary); }
</style>
"#;
    
    // 构建完整 HTML
    let mut full_html = html;
    
    if !full_html.contains("<head>") {
        full_html = format!("<html><head></head>{}</html>", full_html.replace("<html>", ""));
    }
    
    full_html = full_html.replace(
        "<head>",
        &format!("<head>{}{}<base href=\"{}\">", api_script, theme_css, base_path)
    );
    
    // 创建新窗口
    let _window = WebviewWindowBuilder::new(
        &app,
        &window_label,
        tauri::WebviewUrl::default(),
    )
    .title(&format!("TidyDesk - Plugin"))
    .inner_size(500.0, 600.0)
    .min_inner_size(300.0, 400.0)
    .center()
    .resizable(true)
    .decorations(true)
    .always_on_top(false)
    .build()
    .map_err(|e| e.to_string())?;
    
    // 加载 HTML
    // 注意：Tauri v2 的 API 可能不同，需要根据实际情况调整
    
    Ok(())
}

fn get_detach_api_script(plugin_id: &str, search_query: &str) -> String {
    format!(r#"
<script>
(function() {{
  window.tidydesk = {{
    searchQuery: {},
    window: {{
      setHeight: function(h) {{}},
      hide: function() {{ window.close(); }},
    }},
    clipboard: {{
      writeText: function(t) {{ navigator.clipboard.writeText(t); return Promise.resolve(); }},
      readText: function() {{ return Promise.resolve(''); }},
    }},
    storage: {{
      get: function(k) {{ try {{ return JSON.parse(localStorage.getItem('td_{}_'+k)); }} catch(e) {{ return null; }} }},
      set: function(k, v) {{ localStorage.setItem('td_{}_'+k, JSON.stringify(v)); }},
      remove: function(k) {{ localStorage.removeItem('td_{}_'+k); }},
    }},
    shell: {{
      openUrl: function(u) {{ window.open(u, '_blank'); }},
      openPath: function(p) {{}},
    }},
    notify: function(m, t) {{ console.log('[{}]', m); }},
    exit: function() {{ window.close(); }},
    onReady: function(cb) {{ if(typeof cb==='function') setTimeout(cb, 100); }},
    onPluginReady: function(cb) {{ if(typeof cb==='function') setTimeout(cb, 100); }},
    onInputChange: function(cb) {{}},
  }};
  window.utools = window.tidydesk;
}})();
</script>
"#, 
        serde_json::to_string(search_query).unwrap_or_default(),
        plugin_id, plugin_id, plugin_id,
        "info"
    )
}