# Inkdown

Inkdown 是一个 Rust + Tauri 2 的轻量 Markdown 编辑器，提供接近 Typora 的所见即所得体验，并内置大纲、搜索、历史、书签、主题和字号设置。

## 功能

- Milkdown 所见即所得编辑，支持 GFM 表格、任务列表、代码高亮、KaTeX 数学公式和 Mermaid 图表。
- 左侧大纲随文档实时更新，点击标题平滑跳转。
- 全文搜索在 Rust 侧执行，支持位置列表。
- 手动保存：`Ctrl+S`，标题栏显示未保存状态。
- 深浅主题与字号设置持久化。

## 开发

```powershell
npm install
npm run tauri dev
```

## 测试

```powershell
cargo fmt --check
cargo test
cargo clippy -- -D warnings
npm run build
```

在 `src-tauri` 目录执行 Rust 命令。

## GitHub Actions

推送到 `main` 分支、创建 Pull Request 或手动触发时，`.github/workflows/build.yml` 会在 Windows runner 上执行格式检查、测试、clippy，并构建 Tauri 应用。
