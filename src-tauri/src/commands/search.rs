use crate::db::models::SearchResult;
use crate::search::SearchEngine;
use std::sync::Arc;

#[tauri::command]
pub fn search_items(search_engine: tauri::State<'_, Arc<SearchEngine>>, query: String) -> Vec<SearchResult> {
    let results = search_engine.search(&query);
    results
}

#[tauri::command]
pub fn get_recent_apps(search_engine: tauri::State<'_, Arc<SearchEngine>>) -> Vec<SearchResult> {
    search_engine.get_recent(18)
}
