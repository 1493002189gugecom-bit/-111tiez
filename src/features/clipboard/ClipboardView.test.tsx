import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ComponentProps } from "react";
import { describe, expect, it, vi } from "vitest";
import type { ClipboardEntry } from "../../shared/types";
import { ClipboardView } from "./ClipboardView";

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

    await user.click(screen.getAllByRole("button", { name: "AI Summary" })[0]);

    expect(onSummarize).toHaveBeenCalledWith(entries[0]);
  });
});
