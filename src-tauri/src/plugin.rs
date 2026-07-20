use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 插件清单
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub keywords: Vec<PluginKeyword>,
}

/// 插件关键词
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginKeyword {
    pub keyword: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default = "default_keyword_type")]
    #[serde(rename = "type")]
    pub keyword_type: String,
    /// UI 类型插件的入口文件
    #[serde(default)]
    pub main: Option<String>,
    pub action: PluginAction,
    #[serde(default)]
    pub allow_empty: Option<bool>,
}

impl Default for PluginKeyword {
    fn default() -> Self {
        PluginKeyword {
            keyword: String::new(),
            name: String::new(),
            description: String::new(),
            icon: None,
            keyword_type: "action".to_string(),
            main: None,
            action: PluginAction::Builtin { action: String::new() },
            allow_empty: None,
        }
    }
}

fn default_keyword_type() -> String {
    "action".to_string()
}

/// 插件动作类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum PluginAction {
    /// 打开 URL（支持 {q} 占位符）
    #[serde(rename = "open_url")]
    OpenUrl { url: String },
    
    /// 运行系统命令
    #[serde(rename = "run_command")]
    RunCommand { command: String, #[serde(default)] args: Vec<String> },
    
    /// 打开文件/文件夹
    #[serde(rename = "open_path")]
    OpenPath { path: String },
    
    /// 复制文本到剪贴板
    #[serde(rename = "copy_text")]
    CopyText { text: String },
    
    /// 删除文件到回收站
    #[serde(rename = "trash_item")]
    TrashItem { path: String },
    
    /// 在文件夹中显示
    #[serde(rename = "show_in_folder")]
    ShowInFolder { path: String },
    
    /// 复制文件到剪贴板
    #[serde(rename = "copy_file")]
    CopyFile { file_path: String },
    
    /// 复制图片到剪贴板
    #[serde(rename = "copy_image")]
    CopyImage { image_data: String },
    
    /// 粘贴文本到当前活动窗口
    #[serde(rename = "paste_text")]
    PasteText { text: String },
    
    /// 输入字符串到当前活动窗口
    #[serde(rename = "type_string")]
    TypeString { text: String },
    
    /// 获取用户信息
    #[serde(rename = "get_user_info")]
    GetUserInfo,
    
    /// 获取应用版本
    #[serde(rename = "get_app_version")]
    GetAppVersion,
    
    /// 屏幕截图
    #[serde(rename = "capture_screen")]
    CaptureScreen,
    
    /// 内置动作
    #[serde(rename = "builtin")]
    Builtin { action: String },
}

/// 插件搜索结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginSearchResult {
    pub keyword: String,
    pub name: String,
    pub description: String,
    pub icon: Option<String>,
    pub plugin_id: String,
    pub plugin_name: String,
    pub keyword_type: String,
    pub main: Option<String>,
    pub action: PluginAction,
    pub search_query: String,
    pub score: f64,
    pub allow_empty: bool,
}

/// 插件信息（用于列表展示）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub icon: Option<String>,
    pub author: Option<String>,
    pub keyword_count: usize,
    pub keywords: Vec<KeywordInfo>,
    /// 插件目录路径
    pub path: String,
}

/// 关键词信息（用于列表展示）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeywordInfo {
    pub keyword: String,
    pub name: String,
    pub description: String,
    pub keyword_type: String,
    pub action: PluginAction,
}

/// 插件管理器
pub struct PluginManager {
    plugins_dir: PathBuf,
    plugins: Vec<PluginManifest>,
}

impl PluginManager {
    pub fn new() -> Self {
        let plugins_dir = dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".tidydesk")
            .join("plugins");
        
        PluginManager {
            plugins_dir,
            plugins: Vec::new(),
        }
    }
    
    pub fn get_plugin_dir(&self) -> &PathBuf {
        &self.plugins_dir
    }
    
    pub fn load_plugins(&mut self) -> Result<(), String> {
        self.plugins.clear();
        
        if !self.plugins_dir.exists() {
            return Ok(());
        }
        
        let entries = std::fs::read_dir(&self.plugins_dir)
            .map_err(|e| format!("Failed to read plugins directory: {}", e))?;
        
        for entry in entries {
            let entry = entry.map_err(|e| format!("Failed to read entry: {}", e))?;
            let path = entry.path();
            
            if path.is_file() {
                // 处理 .json 文件
                if path.extension().and_then(|ext| ext.to_str()) == Some("json") {
                    match self.load_json_plugin(&path) {
                        Ok(manifest) => self.plugins.push(manifest),
                        Err(e) => tracing::warn!("Failed to load plugin {}: {}", path.display(), e),
                    }
                }
            } else if path.is_dir() {
                // 处理目录插件
                let plugin_json = path.join("plugin.json");
                if plugin_json.exists() {
                    match self.load_json_plugin(&plugin_json) {
                        Ok(manifest) => self.plugins.push(manifest),
                        Err(e) => tracing::warn!("Failed to load plugin {}: {}", path.display(), e),
                    }
                }
            }
        }
        
        tracing::info!("Loaded {} plugins", self.plugins.len());
        Ok(())
    }
    
    fn load_json_plugin(&self, path: &PathBuf) -> Result<PluginManifest, String> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read {}: {}", path.display(), e))?;
        
        let manifest: PluginManifest = serde_json::from_str(&content)
            .map_err(|e| format!("Failed to parse {}: {}", path.display(), e))?;
        
        Ok(manifest)
    }
    
    pub fn get_plugins_info(&self) -> Vec<PluginInfo> {
        self.plugins
            .iter()
            .map(|manifest| {
                let path = if self.plugins_dir.join(format!("{}.json", manifest.id)).exists() {
                    self.plugins_dir.join(format!("{}.json", manifest.id))
                } else {
                    self.plugins_dir.join(&manifest.id)
                };
                
                PluginInfo {
                    id: manifest.id.clone(),
                    name: manifest.name.clone(),
                    version: manifest.version.clone(),
                    description: manifest.description.clone(),
                    icon: manifest.icon.clone(),
                    author: manifest.author.clone(),
                    keyword_count: manifest.keywords.len(),
                    keywords: manifest.keywords.iter().map(|kw| {
                        KeywordInfo {
                            keyword: kw.keyword.clone(),
                            name: kw.name.clone(),
                            description: kw.description.clone(),
                            keyword_type: kw.keyword_type.clone(),
                            action: kw.action.clone(),
                        }
                    }).collect(),
                    path: path.to_string_lossy().to_string(),
                }
            })
            .collect()
    }
    
    pub fn search_keywords(&self, query: &str) -> Vec<PluginSearchResult> {
        let query_lower = query.to_lowercase();
        let mut results = Vec::new();
        
        for manifest in &self.plugins {
            for keyword in &manifest.keywords {
                // 计算匹配分数
                let keyword_lower = keyword.keyword.to_lowercase();
                let name_lower = keyword.name.to_lowercase();
                let desc_lower = keyword.description.to_lowercase();
                
                let mut score = 0.0;
                
                // 完全匹配关键词
                if keyword_lower == query_lower {
                    score = 100.0;
                }
                // 关键词以查询开头
                else if keyword_lower.starts_with(&query_lower) {
                    score = 80.0;
                }
                // 关键词包含查询
                else if keyword_lower.contains(&query_lower) {
                    score = 60.0;
                }
                // 名称包含查询
                else if name_lower.contains(&query_lower) {
                    score = 40.0;
                }
                // 描述包含查询
                else if desc_lower.contains(&query_lower) {
                    score = 20.0;
                }
                
                if score > 0.0 {
                    results.push(PluginSearchResult {
                        keyword: keyword.keyword.clone(),
                        name: keyword.name.clone(),
                        description: keyword.description.clone(),
                        icon: keyword.icon.clone(),
                        plugin_id: manifest.id.clone(),
                        plugin_name: manifest.name.clone(),
                        keyword_type: keyword.keyword_type.clone(),
                        main: keyword.main.clone(),
                        action: keyword.action.clone(),
                        search_query: query.to_string(),
                        score,
                        allow_empty: keyword.allow_empty.unwrap_or(false),
                    });
                }
            }
        }
        
        // 按分数排序
        results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
        
        results
    }
    
    pub fn get_plugin_resource_path(&self, plugin_id: &str) -> PathBuf {
        // 获取插件资源路径
        self.plugins_dir.join(plugin_id)
    }
    
    pub fn read_plugin_html(&self, plugin_id: &str, main_file: &str) -> Result<String, String> {
        let path = self.plugins_dir.join(plugin_id).join(main_file);
        std::fs::read_to_string(&path).map_err(|e| format!("Failed to read {}: {}", path.display(), e))
    }
    
    pub fn execute_action(&self, action: &PluginAction, query: &str) -> Result<(), String> {
        match action {
            PluginAction::OpenUrl { url } => {
                let url = url.replace("{q}", query);
                crate::shell::shell_open(&url)
            }
            PluginAction::OpenPath { path } => {
                crate::shell::shell_open(path)
            }
            PluginAction::RunCommand { command, args } => {
                std::process::Command::new(command)
                    .args(args)
                    .spawn()
                    .map_err(|e| e.to_string())?;
                Ok(())
            }
            PluginAction::CopyText { text } => {
                // 复制到剪贴板
                Ok(())
            }
            PluginAction::TrashItem { path } => {
                std::fs::remove_file(path).map_err(|e| e.to_string())
            }
            PluginAction::ShowInFolder { path } => {
                crate::shell::shell_show_in_folder(path)
            }
            PluginAction::CopyFile { file_path } => {
                // 复制文件到剪贴板
                Ok(())
            }
            PluginAction::CopyImage { image_data } => {
                // 复制图片到剪贴板
                Ok(())
            }
            PluginAction::PasteText { text } => {
                // 粘贴文本到当前活动窗口
                Ok(())
            }
            PluginAction::TypeString { text } => {
                // 输入字符串到当前活动窗口
                Ok(())
            }
            PluginAction::GetUserInfo => {
                // 获取用户信息
                Ok(())
            }
            PluginAction::GetAppVersion => {
                // 获取应用版本
                Ok(())
            }
            PluginAction::CaptureScreen => {
                // 屏幕截图
                Ok(())
            }
            PluginAction::Builtin { action } => {
                // 内置动作
                Ok(())
            }
        }
    }
}


