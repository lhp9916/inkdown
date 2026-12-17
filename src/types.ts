export interface OutlineItem {
  level: number;
  title: string;
  position: number;
  line: number;
  slug: string;
}

export interface SearchResult {
  position: number;
  line: number;
  column: number;
  length: number;
  excerpt: string;
}

export interface Bookmark {
  filePath: string;
  heading: string;
  headingPosition: number;
  scrollOffset: number;
  createdAt: number;
}

export interface HistoryItem {
  filePath: string;
  openedAt: number;
}

export interface AppData {
  history: HistoryItem[];
  bookmarks: Bookmark[];
  theme: "light" | "dark";
  fontSize: number;
}
