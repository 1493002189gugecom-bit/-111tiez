import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ComponentProps } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../../shared/api";
import type { ClipboardEntry } from "../../shared/types";
import { ClipboardView } from "./ClipboardView";

vi.mock("../../shared/api", () => ({
  api: {
    readImageDataUrl: vi.fn(),
    readFileImageDataUrl: vi.fn(),
  },
}));

const entries: ClipboardEntry[] = [
  {
    id: 1,
    content_type: "text",
    content: "First copied value",
    preview: "First copied value",
    source_app: "Notepad",
    source_app_path: "C:\\Windows\\System32\\notepad.exe",
    timestamp: 1_779_840_000_000,
    content_hash: "hash-1",
    is_pinned: false,
    pinned_order: 0,
    use_count: 2,
    is_external: false,
    tags: ["work"],
  },
  {
    id: 2,
    content_type: "text",
    content: "Second copied value",
    preview: "Second copied value",
    source_app: "Code",
    source_app_path: null,
    timestamp: 1_779_840_060_000,
    content_hash: "hash-2",
    is_pinned: true,
    pinned_order: 1,
    use_count: 1,
    is_external: false,
    tags: ["later"],
  },
];

function renderView(overrides: Partial<ComponentProps<typeof ClipboardView>> = {}) {
  return render(
    <ClipboardView
      entries={entries}
      query=""
      onQueryChange={() => undefined}
      onRefresh={() => undefined}
      onCopy={() => undefined}
      onDelete={() => undefined}
      onTogglePin={() => undefined}
      onTagsChange={() => undefined}
      queueIds={[]}
      onQueueChange={() => undefined}
      summaries={{}}
      summarizingIds={[]}
      onSummarize={() => undefined}
      {...overrides}
    />,
  );
}

describe("ClipboardView", () => {
  beforeEach(() => {
    vi.mocked(api.readImageDataUrl).mockReset();
    vi.mocked(api.readFileImageDataUrl).mockReset();
  });

  it("renders history and selects an entry", async () => {
    const user = userEvent.setup();
    renderView();

    expect(screen.getAllByText("First copied value").length).toBeGreaterThan(0);

    await user.click(screen.getByRole("button", { name: /Second copied value/i }));

    expect(screen.getAllByText("Code").length).toBeGreaterThan(0);
    expect(screen.getByText("later")).toBeInTheDocument();
  });

  it("calls copy when Copy button clicked", async () => {
    const user = userEvent.setup();
    const onCopy = vi.fn();
    renderView({ onCopy });

    await user.click(screen.getByRole("button", { name: "Copy" }));

    expect(onCopy).toHaveBeenCalledWith(entries[0]);
  });

  it("exposes the search input by accessible name", () => {
    renderView({ query: "work" });

    expect(screen.getByRole("searchbox", { name: "Search clipboard" })).toHaveValue(
      "work",
    );
  });

  it("calls queue change with the selected entry added", async () => {
    const user = userEvent.setup();
    const onQueueChange = vi.fn();
    renderView({ onQueueChange, queueIds: [] });

    await user.click(screen.getByRole("button", { name: "Queue" }));

    expect(onQueueChange).toHaveBeenCalledWith([entries[0].id]);
  });

  it("uses list item semantics for the empty history row", () => {
    renderView({ entries: [] });

    expect(screen.getByText("No clipboard entries").closest("li")).toBeInTheDocument();
  });

  it("moves selection when the selected entry is removed", async () => {
    const user = userEvent.setup();
    const { rerender } = renderView();

    await user.click(screen.getByRole("button", { name: /Second copied value/i }));
    rerender(
      <ClipboardView
        entries={[entries[0]]}
        query=""
        onQueryChange={() => undefined}
        onRefresh={() => undefined}
        onCopy={() => undefined}
        onDelete={() => undefined}
        onTogglePin={() => undefined}
        onTagsChange={() => undefined}
        queueIds={[]}
        onQueueChange={() => undefined}
        summaries={{}}
        summarizingIds={[]}
        onSummarize={() => undefined}
      />,
    );

    expect(screen.getByRole("heading", { name: "First copied value" })).toBeInTheDocument();
  });

  it("shows AI summary actions for non-image entries", async () => {
    const user = userEvent.setup();
    const onSummarize = vi.fn();
    renderView({ onSummarize });

    await user.click(screen.getByRole("button", { name: "AI Summary" }));

    expect(onSummarize).toHaveBeenCalledWith(entries[0]);
  });

  it("previews an image file entry when the copied file path points to an image", async () => {
    vi.mocked(api.readFileImageDataUrl).mockResolvedValue("data:image/png;base64,abc");
    const imageFileEntry: ClipboardEntry = {
      ...entries[0],
      id: 3,
      content_type: "file",
      content: "C:\\Users\\me\\Pictures\\photo.png",
      preview: "C:\\Users\\me\\Pictures\\photo.png",
    };

    renderView({ entries: [imageFileEntry] });

    expect(await screen.findByRole("img", { name: "Copied file preview" })).toHaveAttribute(
      "src",
      "data:image/png;base64,abc",
    );
    expect(api.readFileImageDataUrl).toHaveBeenCalledWith(imageFileEntry.content);
  });

  it("labels rich text entries distinctly from plain text", () => {
    const richTextEntry: ClipboardEntry = {
      ...entries[0],
      id: 4,
      content_type: "rich_text",
      content: "<p><strong>Styled</strong> copy</p>",
      preview: "Styled copy",
    };

    renderView({ entries: [richTextEntry] });

    expect(screen.getAllByText("rich_text").length).toBeGreaterThan(0);
    expect(screen.getByText("Rich text formatting captured")).toBeInTheDocument();
  });
});
