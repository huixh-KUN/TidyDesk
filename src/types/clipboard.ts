export type ClipboardItemType = 'text' | 'image' | 'file';

export interface ClipboardItem {
  id: string;
  content_type: ClipboardItemType;
  content: string | null;
  preview: string | null;
  hash: string;
  source_app: string | null;
  created_at: string;
}

export interface ClipboardStats {
  total_items: number;
  text_count: number;
  image_count: number;
  file_count: number;
}

export interface ClipboardHistoryResponse {
  items: ClipboardItem[];
  total: number;
}
