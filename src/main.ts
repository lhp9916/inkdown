import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { createEditor } from "./editor";
import DOMPurify from "dompurify";
import { marked } from "marked";
import "./panels";
import type { AppData, OutlineItem, SearchResult } from "./types";
import "./styles.css";

const titleElement = document.querySelector<HTMLSpanElement>("#file-title")!;
const outlineElement = document.querySelector<HTMLElement>("#outline-items")!;
const editorElement = document.querySelector<HTMLDivElement>("#editor")!;
const statusElement = document.querySelector<HTMLSpanElement>("#status")!;
const searchInput = document.querySelector<HTMLInputElement>("#search-input")!;
const searchResults = document.querySelector<HTMLDivElement>("#search-results")!;
const themeToggle = document.querySelector<HTMLButtonElement>("#theme-toggle")!;
const fontIncrease = document.querySelector<HTMLButtonElement>("#font-increase")!;
const fontDecrease = document.querySelector<HTMLButtonElement>("#font-decrease")!;
const emptyOpenButton = document.querySelector<HTMLButtonElement>("#empty-open-button")!;
const editorEmptyState = document.querySelector<HTMLDivElement>(".editor-empty-state")!;

let markdown = "";
let currentPath: string | null = null;
let dirty = false;
let searchMatches: SearchResult[] = [];
let activeSearch = 0;
let appData: AppData = { history: [], bookmarks: [], theme: "light", fontSize: 16 };

function renderMarkdownFallback(content: string): void {
  editorElement.innerHTML = DOMPurify.sanitize(marked.parse(content, { async: false }) as string);
}

function showNotice(message: string): void {
  window.alert(message);
}

function updateStatus(): void {
  statusElement.textContent = currentPath
    ? dirty
      ? "未保存"
      : "已保存"
    : "未打开文件";
  titleElement.textContent = currentPath
    ? `${currentPath.split(/[\\/]/).pop()}${dirty ? " •" : ""}`
    : "未打开文件";
  emptyOpenButton.disabled = Boolean(currentPath);
  editorEmptyState.classList.toggle("hidden", Boolean(currentPath));
}

async function persistAppData(): Promise<void> {
  await invoke("save_app_data", { data: appData });
}

async function extractOutline(content: string): Promise<OutlineItem[]> {
  return invoke<OutlineItem[]>("extract_outline", { content });
}

async function renderOutline(content: string): Promise<void> {
  outlineElement.innerHTML = "";
  for (const item of await extractOutline(content)) {
    const button = document.createElement("button");
    button.className = `outline-item level-${item.level}`;
    button.textContent = item.title;
    button.addEventListener("click", () => {
      const heading = [...editorElement.querySelectorAll("h1, h2, h3, h4, h5, h6")]
        .find((element) => element.textContent?.trim() === item.title);
      heading?.scrollIntoView({ behavior: "smooth", block: "start" });
    });
    outlineElement.appendChild(button);
  }
}

function renderSearchResults(): void {
  searchResults.innerHTML = "";
  if (!searchMatches.length) {
    searchResults.textContent = "无结果";
    return;
  }
  searchMatches.forEach((match, index) => {
    const button = document.createElement("button");
    button.className = index === activeSearch ? "search-result active" : "search-result";
    button.textContent = `${match.line}:${match.column} ${match.excerpt}`;
    button.addEventListener("click", () => {
      activeSearch = index;
      editorElement.focus();
    });
    searchResults.appendChild(button);
  });
}

async function search(): Promise<void> {
  if (!currentPath) return;
  const query = searchInput.value.trim();
  if (!query) {
    searchMatches = [];
    renderSearchResults();
    return;
  }
  searchMatches = await invoke<SearchResult[]>("search_document", {
    path: currentPath,
    query,
  });
  activeSearch = 0;
  renderSearchResults();
}

async function openPath(path: string): Promise<void> {
  try {
    currentPath = path;
    markdown = await invoke<string>("open_document", { path: currentPath });
    editorElement.classList.remove("empty-editor");
    dirty = false;
    renderMarkdownFallback(markdown);
    try {
      await createEditor(editorElement, markdown, (value) => {
        markdown = value;
        dirty = true;
        updateStatus();
        void renderOutline(value);
      });
    } catch {
      editorElement.classList.add("read-only");
    }
    const now = Date.now();
    const filePath = currentPath;
    appData.history = [
      { filePath, openedAt: now },
      ...appData.history.filter((item) => item.filePath !== currentPath),
    ].slice(0, 20);
    await persistAppData();
    await renderOutline(markdown);
    updateStatus();
  } catch (error) {
    currentPath = null;
    markdown = "";
    dirty = false;
    updateStatus();
    showNotice(error instanceof Error ? error.message : "打开文件失败，请重试");
  }
}

async function openDocument(): Promise<void> {
  const selected = await open({
    multiple: false,
    filters: [{ name: "Markdown", extensions: ["md", "markdown"] }],
  });
  if (!selected) return;
  await openPath(selected);
}

void getCurrentWebview().onDragDropEvent((event) => {
  if (event.payload.type !== "drop") return;
  const path = event.payload.paths.find((item) => /\.(?:md|markdown)$/i.test(item));
  if (path) void openPath(path);
});

async function saveDocument(): Promise<void> {
  try {
    if (!currentPath) {
      const selected = await save({
        filters: [{ name: "Markdown", extensions: ["md", "markdown"] }],
      });
      if (!selected) return;
      currentPath = selected;
    }
    await invoke("save_document", { path: currentPath, content: markdown });
    dirty = false;
    updateStatus();
  } catch (error) {
    showNotice(error instanceof Error ? error.message : "保存文件失败，请重试");
  }
}

document.querySelector<HTMLButtonElement>("#open-button")!.addEventListener("click", openDocument);
emptyOpenButton.addEventListener("click", openDocument);
emptyOpenButton.addEventListener("click", openDocument);
document.querySelector<HTMLButtonElement>("#save-button")!.addEventListener("click", saveDocument);
document.addEventListener("keydown", (event) => {
  if (event.ctrlKey && event.key.toLowerCase() === "s") {
    event.preventDefault();
    void saveDocument();
  }
});
searchInput.addEventListener("input", () => void search());

themeToggle.addEventListener("click", () => {
  appData.theme = appData.theme === "light" ? "dark" : "light";
  document.documentElement.dataset.theme = appData.theme;
  void persistAppData();
});

fontIncrease.addEventListener("click", () => {
  appData.fontSize = Math.min(24, appData.fontSize + 1);
  document.documentElement.style.setProperty("--content-font-size", `${appData.fontSize}px`);
  void persistAppData();
});

fontDecrease.addEventListener("click", () => {
  appData.fontSize = Math.max(12, appData.fontSize - 1);
  document.documentElement.style.setProperty("--content-font-size", `${appData.fontSize}px`);
  void persistAppData();
});

async function initialize(): Promise<void> {
  appData = await invoke<AppData>("load_app_data");
  document.documentElement.dataset.theme = appData.theme;
  document.documentElement.style.setProperty("--content-font-size", `${appData.fontSize}px`);
  updateStatus();
  const startupPath = await invoke<string | null>("startup_file_path");
  if (startupPath) await openPath(startupPath);
}

void initialize();
