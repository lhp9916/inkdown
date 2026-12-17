use crate::core::{self, AppData, OutlineItem, SearchResult};
use serde::Deserialize;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize)]
pub struct OpenRequest {
    pub path: String,
}

#[derive(Debug, Deserialize)]
pub struct SaveRequest {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Deserialize)]
pub struct SearchRequest {
    pub path: String,
    pub query: String,
}

#[derive(Debug, Deserialize)]
pub struct SearchTextRequest {
    pub content: String,
    pub query: String,
}

#[derive(Debug, Deserialize)]
pub struct ResolveAssetRequest {
    pub document_path: String,
    pub source: String,
}

#[derive(Debug, Deserialize)]
pub struct SaveAppDataRequest {
    pub data: AppData,
}

#[tauri::command]
pub fn open_document(request: OpenRequest) -> Result<String, String> {
    let path = PathBuf::from(&request.path);
    core::read_document(&path)
}

#[tauri::command]
pub fn startup_file_path() -> Result<Option<String>, String> {
    Ok(env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .find(|path| path.is_file())
        .and_then(|path| path.to_str().map(str::to_string)))
}

#[tauri::command]
pub fn save_document(request: SaveRequest) -> Result<(), String> {
    core::write_document(Path::new(&request.path), &request.content)
}

#[tauri::command]
pub fn search_document(request: SearchRequest) -> Result<Vec<SearchResult>, String> {
    let content = core::read_document(Path::new(&request.path))?;
    core::search_document(&content, &request.query)
}

#[tauri::command]
pub fn search_text(request: SearchTextRequest) -> Result<Vec<SearchResult>, String> {
    core::search_document(&request.content, &request.query)
}

#[tauri::command]
pub fn extract_outline(request: SearchTextRequest) -> Vec<OutlineItem> {
    core::extract_outline(&request.content)
}

#[tauri::command]
pub fn resolve_local_asset(request: ResolveAssetRequest) -> Result<String, String> {
    let document = PathBuf::from(&request.document_path);
    let base = document
        .parent()
        .ok_or_else(|| "无法确定文档目录".to_string())?;
    let source = request.source.replace('/', "\\");
    let candidate = if Path::new(&source).is_absolute() {
        PathBuf::from(&source)
    } else {
        base.join(source)
    };
    let canonical = candidate
        .canonicalize()
        .map_err(|_| "本地图片不存在或无法访问".to_string())?;
    let extension = canonical
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase())
        .unwrap_or_default();

    if !matches!(
        extension.as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp"
    ) {
        return Err("仅支持常见图片格式".to_string());
    }

    canonical
        .to_str()
        .map(str::to_string)
        .ok_or_else(|| "图片路径无法编码".to_string())
}

#[tauri::command]
pub fn load_app_data(app: AppHandle) -> Result<AppData, String> {
    let path = data_path(&app)?;
    match fs::read_to_string(&path) {
        Ok(content) => {
            serde_json::from_str(&content).map_err(|error| format!("配置解析失败: {error}"))
        }
        Err(_) => Ok(AppData::default()),
    }
}

#[tauri::command]
pub fn save_app_data(request: SaveAppDataRequest, app: AppHandle) -> Result<(), String> {
    let path = data_path(&app)?;
    let content = serde_json::to_vec_pretty(&request.data)
        .map_err(|error| format!("配置序列化失败: {error}"))?;
    fs::write(path, content).map_err(|error| format!("配置写入失败: {error}"))
}

fn data_path(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map_err(|error| format!("无法确定配置目录: {error}"))
        .map(|path| path.join("app-data.json"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn open_and_save_document() {
        let temp = TempDir::new().unwrap();
        let path = temp.path().join("sample.md");
        core::write_document(&path, "# hello").unwrap();
        assert_eq!(core::read_document(&path).unwrap(), "# hello");
    }

    #[test]
    fn rejects_unsupported_extensions() {
        let temp = TempDir::new().unwrap();
        let path = temp.path().join("sample.txt");
        assert!(core::read_document(&path).is_err());
    }

    #[test]
    fn searches_case_sensitive_matches_with_positions() {
        let content = "Hello Rust\n世界 Rust";
        let results = core::search_document(content, "Rust").unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].line, 1);
        assert_eq!(results[1].line, 2);
        assert_eq!(results[1].column, 4);
    }

    #[test]
    fn search_reports_correct_line_for_second_match() {
        let content = "Alpha\nBeta\nAlpha";
        let results = core::search_document(content, "Alpha").unwrap();
        assert_eq!(results[1].line, 3);
    }

    #[test]
    fn extracts_outline_and_skips_fenced_code() {
        let content = "# 标题一\n\n```text\n# 代码标题\n```\n\n## 标题二\n";
        let outline = core::extract_outline(content);
        assert_eq!(outline.len(), 2);
        assert_eq!(outline[0].level, 1);
        assert_eq!(outline[1].title, "标题二");
    }
}
