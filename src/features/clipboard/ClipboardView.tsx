import { useEffect, useMemo, useState } from "react";
import {
  ClipboardList,
  Copy,
  ListPlus,
  Pin,
  PinOff,
  RefreshCw,
  Search,
  Sparkles,
  Trash2,
} from "lucide-react";
import { PasteQueuePanel } from "../pasteQueue/PasteQueuePanel";
import { TagEditor } from "../tags/TagEditor";
import type { ReactNode } from "react";
import { api } from "../../shared/api";
import type { ClipboardEntry } from "../../shared/types";

interface Props {
  entries: ClipboardEntry[];
  query: string;
  onQueryChange: (query: string) => void;
  onRefresh: () => void;
  onCopy: (entry: ClipboardEntry) => void;
  onDelete: (entry: ClipboardEntry) => void;
  onTogglePin: (entry: ClipboardEntry) => void;
  onTagsChange: (entry: ClipboardEntry, tags: string[]) => void;
  queueIds: number[];
  onQueueChange: (ids: number[]) => void;
  summaries: Record<number, string>;
  summarizingIds: number[];
  onSummarize: (entry: ClipboardEntry) => void;
  settingsSlot?: ReactNode;
}

function formatTimestamp(timestamp: number) {
  return new Intl.DateTimeFormat(undefined, {
    month: "short",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
  }).format(new Date(timestamp));
}

export function ClipboardView({
  entries,
  query,
  onQueryChange,
  onRefresh,
  onCopy,
  onDelete,
  onTogglePin,
  onTagsChange,
  queueIds,
  onQueueChange,
  summaries,
  summarizingIds,
  onSummarize,
  settingsSlot,
}: Props) {
  const [selectedId, setSelectedId] = useState<number | null>(entries[0]?.id ?? null);
  const [imagePreviewSrc, setImagePreviewSrc] = useState<string | null>(null);
  const selected = useMemo(
    () => entries.find((entry) => entry.id === selectedId) ?? entries[0] ?? null,
    [entries, selectedId],
  );

  useEffect(() => {
    const hasSelectedEntry = entries.some((entry) => entry.id === selectedId);
    const nextSelectedId = entries[0]?.id ?? null;

    if (!hasSelectedEntry && selectedId !== nextSelectedId) {
      setSelectedId(nextSelectedId);
    }
  }, [entries, selectedId]);

  const selectedIsQueued = selected ? queueIds.includes(selected.id) : false;

  useEffect(() => {
    let disposed = false;

    if (selected?.content_type !== "image" && selected?.content_type !== "file") {
      setImagePreviewSrc(null);
      return () => {
        disposed = true;
      };
    }

    const previewRequest =
      selected.content_type === "image"
        ? api.readImageDataUrl(selected.content)
        : api.readFileImageDataUrl(selected.content);

    previewRequest
      .then((src) => {
        if (!disposed) {
          setImagePreviewSrc(src);
        }
      })
      .catch(() => {
        if (!disposed) {
          setImagePreviewSrc(null);
        }
      });

    return () => {
      disposed = true;
    };
  }, [selected]);

  function handleQueueToggle(entry: ClipboardEntry) {
    onQueueChange(
      queueIds.includes(entry.id)
        ? queueIds.filter((id) => id !== entry.id)
        : [...queueIds, entry.id],
    );
  }

  return (
    <main className="app-shell">
      <section className="history-pane" aria-label="Clipboard history">
        <div className="app-bar">
          <div className="app-brand">
            <ClipboardList aria-hidden="true" size={18} />
            <h1>Clipboard</h1>
          </div>
          <button className="icon-button" type="button" onClick={onRefresh} aria-label="Refresh">
            <RefreshCw aria-hidden="true" size={16} />
          </button>
        </div>

        <label className="search-box">
          <Search aria-hidden="true" size={15} />
          <input
            aria-label="Search clipboard"
            value={query}
            onChange={(event) => onQueryChange(event.target.value)}
            placeholder="Search history"
            type="search"
          />
        </label>

        <ul className="history-list">
          {entries.length === 0 ? (
            <li className="empty-state">No clipboard entries</li>
          ) : (
            entries.map((entry) => (
              <li key={entry.id}>
                <button
                  className={`history-row ${entry.id === selected?.id ? "selected" : ""}`}
                  onClick={() => setSelectedId(entry.id)}
                  type="button"
                >
                  <span className="row-topline">
                    <span className="row-kind">{entry.content_type}</span>
                    <span className="row-time">{formatTimestamp(entry.timestamp)}</span>
                  </span>
                  <span className="row-preview">{entry.preview || entry.content || "(empty)"}</span>
                  <span className="row-meta">
                    <span>{entry.source_app ?? "Unknown app"}</span>
                    {entry.is_pinned ? <span>Pinned</span> : null}
                    {queueIds.includes(entry.id) ? <span>Queued</span> : null}
                  </span>
                </button>
              </li>
            ))
          )}
        </ul>
      </section>

      <section className="detail-pane" aria-label="Selected clipboard entry">
        {selected ? (
          <>
            <div className="detail-header">
              <div className="detail-title">
                <p className="section-kicker">{selected.content_type}</p>
                <h2>{selected.preview || selected.content || "(empty)"}</h2>
              </div>
              <div className="detail-actions">
                <button type="button" onClick={() => onCopy(selected)}>
                  <Copy aria-hidden="true" size={15} />
                  <span>Copy</span>
                </button>
                <button type="button" onClick={() => onTogglePin(selected)}>
                  {selected.is_pinned ? (
                    <PinOff aria-hidden="true" size={15} />
                  ) : (
                    <Pin aria-hidden="true" size={15} />
                  )}
                  <span>{selected.is_pinned ? "Unpin" : "Pin"}</span>
                </button>
                <button type="button" onClick={() => handleQueueToggle(selected)}>
                  <ListPlus aria-hidden="true" size={15} />
                  <span>{selectedIsQueued ? "Unqueue" : "Queue"}</span>
                </button>
                {selected.content_type !== "image" ? (
                  <button
                    type="button"
                    onClick={() => onSummarize(selected)}
                    disabled={summarizingIds.includes(selected.id)}
                  >
                    <Sparkles aria-hidden="true" size={15} />
                    <span>
                      {summarizingIds.includes(selected.id) ? "Summarizing" : "AI Summary"}
                    </span>
                  </button>
                ) : null}
                <button className="danger" type="button" onClick={() => onDelete(selected)}>
                  <Trash2 aria-hidden="true" size={15} />
                  <span>Delete</span>
                </button>
              </div>
            </div>

            <dl className="detail-grid">
              <div>
                <dt>Source app</dt>
                <dd>{selected.source_app ?? "Unknown"}</dd>
              </div>
              <div>
                <dt>Captured</dt>
                <dd>{formatTimestamp(selected.timestamp)}</dd>
              </div>
              <div>
                <dt>Uses</dt>
                <dd>{selected.use_count}</dd>
              </div>
              <div>
                <dt>Hash</dt>
                <dd>{selected.content_hash}</dd>
              </div>
            </dl>

            <div className="tags-panel">
              <span className="field-label">Tags</span>
              <TagEditor
                tags={selected.tags}
                onChange={(tags) => onTagsChange(selected, tags)}
              />
            </div>

            <PasteQueuePanel
              entries={entries}
              queueIds={queueIds}
              onQueueChange={onQueueChange}
            />

            {settingsSlot}

            {selected.content_type === "rich_text" ? (
              <section className="format-panel" aria-label="Clipboard format">
                <h3>Rich text formatting captured</h3>
                <p>Copying this entry back preserves the rich text payload when the target app accepts formatted clipboard content.</p>
              </section>
            ) : null}

            {selected.content_type !== "image" && summaries[selected.id] ? (
              <section className="summary-panel" aria-label="AI summary">
                <h3>AI Summary</h3>
                <p>{summaries[selected.id]}</p>
              </section>
            ) : null}

            {imagePreviewSrc ? (
              <figure className="image-preview">
                <img
                  src={imagePreviewSrc}
                  alt={selected.content_type === "file" ? "Copied file preview" : "Clipboard capture"}
                />
                <figcaption>{selected.content}</figcaption>
              </figure>
            ) : (
              <pre className="content-preview">{selected.content}</pre>
            )}
          </>
        ) : (
          <div className="detail-empty">Select an entry to inspect it</div>
        )}
      </section>
    </main>
  );
}
