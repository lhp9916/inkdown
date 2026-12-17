# Inkdown 架构

Inkdown 是一个 Tauri 2 桌面应用。Rust 层负责文件、搜索、历史和书签持久化；WebView 层负责编辑器 UI。

## 分层

- **Rust core**：无 UI 依赖，命令封装纯逻辑，便于单元测试。
- **Tauri commands**：薄适配层，只做路径校验、状态管理和 JSON 序列化。
- **WebView UI**：状态驱动，只通过 `invoke` 调用白名单命令。

## 编辑器

前端采用 Milkdown WYSIWYG 编辑器。它以 ProseMirror 为基础，文档模型即渲染后的文档树，输入和排版同步完成，避免“源码再渲染”的双份状态。
