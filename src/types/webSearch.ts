export interface WebSearchEngine {
  id: string;
  name: string;
  url: string; // URL template with {q} placeholder
  icon?: string;
  enabled: boolean;
}

export const DEFAULT_SEARCH_ENGINES: WebSearchEngine[] = [
  {
    id: "baidu",
    name: "百度搜索",
    url: "https://www.baidu.com/s?wd={q}",
    icon: "https://www.baidu.com/favicon.ico",
    enabled: true,
  },
  {
    id: "bing",
    name: "必应搜索",
    url: "https://www.bing.com/search?q={q}",
    icon: "https://www.bing.com/favicon.ico",
    enabled: true,
  },
  {
    id: "google",
    name: "Google",
    url: "https://www.google.com/search?q={q}",
    icon: "https://www.google.com/favicon.ico",
    enabled: true,
  },
  {
    id: "github",
    name: "GitHub",
    url: "https://github.com/search?q={q}",
    icon: "https://github.com/favicon.ico",
    enabled: true,
  },
  {
    id: "stackoverflow",
    name: "Stack Overflow",
    url: "https://stackoverflow.com/search?q={q}",
    icon: "https://stackoverflow.com/favicon.ico",
    enabled: true,
  },
];
