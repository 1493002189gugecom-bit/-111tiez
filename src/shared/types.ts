export type ClipboardContentType = "text" | "image" | "file";

export interface ClipboardEntry {
  id: number;
  content_type: ClipboardContentType;
  content: string;
  preview: string;
  source_app: string | null;
  source_app_path: string | null;
  timestamp: number;
  content_hash: string;
  is_pinned: boolean;
  pinned_order: number;
  use_count: number;
  is_external: boolean;
  tags: string[];
}
