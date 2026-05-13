import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { ClipboardView } from "./features/clipboard/ClipboardView";
import { SettingsPanel } from "./features/settings/SettingsPanel";
import { api } from "./shared/api";
import type { ClipboardEntry } from "./shared/types";

function App() {
  const [entries, setEntries] = useState<ClipboardEntry[]>([]);
  const [queueIds, setQueueIds] = useState<number[]>([]);
  const [query, setQuery] = useState("");
  const [error, setError] = useState<string | null>(null);
  const refreshRequestId = useRef(0);
  const queueMutationId = useRef(0);

  const refresh = useCallback(async (nextQuery: string) => {
    const requestId = refreshRequestId.current + 1;
    const queueMutationIdAtStart = queueMutationId.current;
    refreshRequestId.current = requestId;

    try {
      const [nextEntries, nextQueue] = await Promise.all([
        api.history(nextQuery),
        api.getQueue(),
      ]);
      if (requestId !== refreshRequestId.current) {
        return;
      }
      setEntries(nextEntries);
      if (queueMutationIdAtStart === queueMutationId.current) {
        setQueueIds(nextQueue);
      }
      setError(null);
    } catch (err) {
      if (requestId === refreshRequestId.current) {
        setError(err instanceof Error ? err.message : String(err));
      }
    }
  }, []);

  useEffect(() => {
    void refresh("");
  }, [refresh]);

  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;

    listen("clipboard-changed", () => {
      void refresh(query);
    })
      .then((nextUnlisten) => {
        if (disposed) {
          nextUnlisten();
          return;
        }
        unlisten = nextUnlisten;
      })
      .catch((err) => {
        setError(err instanceof Error ? err.message : String(err));
      });

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [query, refresh]);

  useEffect(() => {
    const timeout = window.setTimeout(() => {
      void refresh(query);
    }, 250);
    return () => window.clearTimeout(timeout);
  }, [query, refresh]);

  useEffect(() => {
    const interval = window.setInterval(() => {
      void refresh(query);
    }, 1000);
    return () => window.clearInterval(interval);
  }, [query, refresh]);

  async function updateAfter(action: () => Promise<void>) {
    try {
      await action();
      await refresh(query);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }

  async function updateQueue(ids: number[]) {
    const mutationId = queueMutationId.current + 1;
    queueMutationId.current = mutationId;

    try {
      await api.setQueue(ids);
      if (mutationId === queueMutationId.current) {
        setQueueIds(ids);
        setError(null);
      }
    } catch (err) {
      if (mutationId === queueMutationId.current) {
        setError(err instanceof Error ? err.message : String(err));
        await refresh(query);
      }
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
        onCopy={(entry) => void updateAfter(() => api.copyEntry(entry.id))}
        onDelete={(entry) => void updateAfter(() => api.deleteEntry(entry.id))}
        onTogglePin={(entry) =>
          void updateAfter(() => api.setPinned(entry.id, !entry.is_pinned))
        }
        onTagsChange={(entry, tags) =>
          void updateAfter(() => api.setTags(entry.id, tags))
        }
        queueIds={queueIds}
        onQueueChange={(ids) => void updateQueue(ids)}
        settingsSlot={
          <SettingsPanel
            onAddSample={() =>
              void updateAfter(() =>
                api
                  .addManualText(`Sample clipboard note ${new Date().toLocaleTimeString()}`)
                  .then(() => undefined)
              )
            }
            onClearUnpinned={() => void updateAfter(() => api.clearUnpinned())}
          />
        }
      />
    </>
  );
}

export default App;
