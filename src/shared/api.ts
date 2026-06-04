import { invoke } from "@tauri-apps/api/core";
import type { AiSettings, AiSettingsInput, ClipboardEntry } from "./types";

export const api = {
  history(query?: string) {
    return invoke<ClipboardEntry[]>("get_clipboard_history", {
      query: query?.trim() ? query : null,
    });
  },
  addManualText(content: string) {
    return invoke<number>("add_manual_text", { content });
  },
  deleteEntry(id: number) {
    return invoke<void>("delete_clipboard_entry", { id });
  },
  clearUnpinned() {
    return invoke<void>("clear_unpinned_history");
  },
  setPinned(id: number, pinned: boolean) {
    return invoke<void>("set_clipboard_pinned", { id, pinned });
  },
  setTags(id: number, tags: string[]) {
    return invoke<void>("set_clipboard_tags", { id, tags });
  },
  getQueue() {
    return invoke<number[]>("get_paste_queue");
  },
  setQueue(ids: number[]) {
    return invoke<void>("set_paste_queue", { ids });
  },
  copyEntry(id: number) {
    return invoke<void>("copy_entry_to_clipboard", { id });
  },
  readImageDataUrl(path: string) {
    return invoke<string>("read_image_data_url", { path });
  },
  readFileImageDataUrl(content: string) {
    return invoke<string>("read_file_image_data_url", { content });
  },
  getAiSettings() {
    return invoke<AiSettings>("get_ai_settings");
  },
  connectAiSettings(input: AiSettingsInput) {
    return invoke<AiSettings>("connect_ai_settings", { input });
  },
  summarizeEntry(id: number) {
    return invoke<string>("summarize_clipboard_entry", { id });
  },
};
