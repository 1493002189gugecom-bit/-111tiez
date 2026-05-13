import type { ClipboardEntry } from "../../shared/types";

interface PasteQueuePanelProps {
  entries: ClipboardEntry[];
  queueIds: number[];
  onQueueChange: (ids: number[]) => void;
}

export function PasteQueuePanel({
  entries,
  queueIds,
  onQueueChange,
}: PasteQueuePanelProps) {
  const queuedEntries = queueIds
    .map((id) => entries.find((entry) => entry.id === id))
    .filter((entry): entry is ClipboardEntry => Boolean(entry));

  return (
    <section className="queue-panel" aria-label="Paste queue">
      <div className="panel-heading">
        <h3>Paste Queue</h3>
        {queuedEntries.length > 0 ? (
          <button onClick={() => onQueueChange([])} type="button">
            Clear
          </button>
        ) : null}
      </div>
      {queuedEntries.length === 0 ? <p className="empty-inline">Queue is empty</p> : null}
      <ol className="queue-list">
        {queuedEntries.map((entry, index) => (
          <li className="queue-row" key={`${entry.id}-${index}`}>
            <span className="queue-index">{index + 1}</span>
            <span className="queue-preview">{entry.preview || entry.content || "(empty)"}</span>
            <button
              onClick={() => onQueueChange(queueIds.filter((_, idx) => idx !== index))}
              type="button"
            >
              Remove
            </button>
          </li>
        ))}
      </ol>
    </section>
  );
}
