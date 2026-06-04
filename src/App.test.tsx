import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import App from "./App";
import { api } from "./shared/api";
import type { ClipboardEntry } from "./shared/types";

vi.mock("./shared/api", () => ({
  api: {
    history: vi.fn(),
    getQueue: vi.fn(),
    setQueue: vi.fn(),
    deleteEntry: vi.fn(),
    setPinned: vi.fn(),
    setTags: vi.fn(),
    addManualText: vi.fn(),
    clearUnpinned: vi.fn(),
    copyEntry: vi.fn(),
    readImageDataUrl: vi.fn(),
    readFileImageDataUrl: vi.fn(),
    getAiSettings: vi.fn(),
    connectAiSettings: vi.fn(),
    summarizeEntry: vi.fn(),
  },
}));

const entry: ClipboardEntry = {
  id: 1,
  content_type: "text",
  content: "Queued value",
  preview: "Queued value",
  source_app: "Notepad",
  source_app_path: null,
  timestamp: 1_779_840_000_000,
  content_hash: "hash-1",
  is_pinned: false,
  pinned_order: 0,
  use_count: 1,
  is_external: false,
  tags: [],
};

function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>((nextResolve) => {
    resolve = nextResolve;
  });
  return { promise, resolve };
}

describe("App", () => {
  beforeEach(() => {
    vi.mocked(api.history).mockResolvedValue([entry]);
    vi.mocked(api.getQueue).mockResolvedValue([]);
    vi.mocked(api.getAiSettings).mockResolvedValue({
      provider: "deepseek",
      base_url: "https://api.deepseek.com",
      model: "deepseek-chat",
      api_key_configured: false,
    });
    vi.mocked(api.setQueue).mockReset();
  });

  it("applies a successful queue mutation even when a later refresh starts", async () => {
    const user = userEvent.setup();
    const queueSave = deferred<void>();
    vi.mocked(api.setQueue).mockReturnValue(queueSave.promise);
    render(<App />);

    await screen.findByRole("button", { name: "Queue" });
    await user.click(screen.getByRole("button", { name: "Queue" }));
    await user.click(screen.getByRole("button", { name: "Refresh" }));

    queueSave.resolve();

    await waitFor(() => {
      expect(screen.getByRole("button", { name: "Unqueue" })).toBeInTheDocument();
    });
  });
});
