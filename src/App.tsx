import { useCallback, useEffect, useState } from "react";
import { ClipboardView } from "./features/clipboard/ClipboardView";
import { api } from "./shared/api";
import type { ClipboardEntry } from "./shared/types";

function App() {
  const [entries, setEntries] = useState<ClipboardEntry[]>([]);
  const [queueIds, setQueueIds] = useState<number[]>([]);
  const [query, setQuery] = useState("");
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async (nextQuery: string) => {
    try {
      const [nextEntries, nextQueue] = await Promise.all([
        api.history(nextQuery),
        api.getQueue(),
      ]);
      setEntries(nextEntries);
      setQueueIds(nextQueue);
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }, []);

  useEffect(() => {
    void refresh("");
  }, [refresh]);

  useEffect(() => {
    const timeout = window.setTimeout(() => {
      void refresh(query);
    }, 250);
    return () => window.clearTimeout(timeout);
  }, [query, refresh]);

  async function updateAfter(action: () => Promise<void>) {
    try {
      await action();
      await refresh(query);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }

  return (
    <>
      {error ? <div className="toast" role="alert">{error}</div> : null}
      <ClipboardView
        entries={entries}
        query={query}
        onQueryChange={setQuery}
        onRefresh={() => void refresh(query)}
        onCopy={() => undefined}
        onDelete={(entry) => void updateAfter(() => api.deleteEntry(entry.id))}
        onTogglePin={(entry) =>
          void updateAfter(() => api.setPinned(entry.id, !entry.is_pinned))
        }
        onTagsChange={(entry, tags) =>
          void updateAfter(() => api.setTags(entry.id, tags))
        }
        queueIds={queueIds}
        onQueueChange={(ids) => {
          setQueueIds(ids);
          void updateAfter(() => api.setQueue(ids));
        }}
      />
    </>
  );
}

export default App;
