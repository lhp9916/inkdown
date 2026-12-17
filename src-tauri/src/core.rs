use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct SearchResult {
    pub position: usize,
    pub line: usize,
    pub column: usize,
    pub length: usize,
    pub excerpt: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct OutlineItem {
    pub level: usize,
    pub title: String,
    pub position: usize,
    pub line: usize,
    pub slug: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub file_path: String,
    pub heading: String,
    pub heading_position: usize,
    pub scroll_offset: f64,
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryItem {
    pub file_path: String,
    pub opened_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppData {
    #[serde(default)]
    pub history: Vec<HistoryItem>,
    #[serde(default)]
    pub bookmarks: Vec<Bookmark>,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_font_size")]
    pub font_size: u16,
}

fn default_theme() -> String {
    "light".to_string()
}

fn default_font_size() -> u16 {
    16
}

impl Default for AppData {
    fn default() -> Self {
        Self {
            history: Vec::new(),
            bookmarks: Vec::new(),
            theme: default_theme(),
            font_size: default_font_size(),
        }
    }
}

pub fn normalize_extension(path: &Path) -> Result<(), String> {
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase())
        .unwrap_or_default();

    if extension == "md" || extension == "markdown" {
        Ok(())
    } else {
        Err("仅支持 .md 或 .markdown 文件".to_string())
    }
}

pub fn read_document(path: &Path) -> Result<String, String> {
    normalize_extension(path)?;
    fs::read_to_string(path).map_err(|error| format!("读取文件失败: {error}"))
}

pub fn write_document(path: &Path, content: &str) -> Result<(), String> {
    normalize_extension(path)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("创建目录失败: {error}"))?;
    }
    fs::write(path, content).map_err(|error| format!("写入文件失败: {error}"))
}

pub fn search_document(content: &str, query: &str) -> Result<Vec<SearchResult>, String> {
    if query.is_empty() {
        return Err("搜索内容不能为空".to_string());
    }

    let mut results = Vec::new();

    for (position, _) in content.match_indices(query) {
        let line = content[..position].matches('\n').count() + 1;
        let line_start_position = content[..position]
            .rfind('\n')
            .map(|offset| offset + 1)
            .unwrap_or(0);
        let column = content[line_start_position..position].chars().count() + 1;
        let start = position.saturating_sub(24);
        let end = (position + query.len() + 24).min(content.len());
        results.push(SearchResult {
            position,
            line,
            column,
            length: query.len(),
            excerpt: content[start..end].replace('\n', " "),
        });
    }

    Ok(results)
}

fn slugify(title: &str) -> String {
    let mut slug = String::new();
    for character in title.trim().chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character.to_ascii_lowercase());
        } else if character.is_whitespace() || character == '-' || character == '_' {
            if !slug.ends_with('-') {
                slug.push('-');
            }
        } else {
            slug.push(character);
        }
    }
    slug.trim_matches('-').to_string()
}

pub fn extract_outline(content: &str) -> Vec<OutlineItem> {
    let mut items = Vec::new();
    let mut position = 0;
    let mut in_fence = false;

    for line in content.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
        }

        if !in_fence && trimmed.starts_with('#') {
            let level = trimmed.chars().take_while(|value| *value == '#').count();
            if level <= 6 {
                let title = trimmed
                    .get(level..)
                    .map(|value| value.trim())
                    .unwrap_or_default()
                    .to_string();
                if !title.is_empty() {
                    let slug = slugify(&title);
                    let line_number = content[..position].lines().count() + 1;
                    items.push(OutlineItem {
                        level,
                        title,
                        position,
                        line: line_number,
                        slug,
                    });
                }
            }
        }
        position += line.len();
    }

    items
}
