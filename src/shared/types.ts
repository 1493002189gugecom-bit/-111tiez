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

export interface AiSettings {
  provider: string;
  base_url: string;
  model: string;
  language: string;
  api_key_configured: boolean;
}

export interface AiSettingsInput {
  provider: string;
  base_url: string;
  model: string;
  language: string;
  api_key: string;
}
