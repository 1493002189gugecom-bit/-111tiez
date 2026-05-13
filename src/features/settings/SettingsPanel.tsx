import { Keyboard, Plus, Trash2 } from "lucide-react";

interface Props {
  onAddSample: () => void;
  onClearUnpinned: () => void;
}

export function SettingsPanel({ onAddSample, onClearUnpinned }: Props) {
  return (
    <section className="settings-panel" aria-label="Settings">
      <div className="settings-heading">
        <Keyboard aria-hidden="true" size={15} />
        <h2>Settings</h2>
      </div>
      <dl className="hotkey-list">
        <div>
          <dt>Main</dt>
          <dd>Ctrl+Alt+Space</dd>
        </div>
        <div>
          <dt>Paste next</dt>
          <dd>Alt+V</dd>
        </div>
      </dl>
      <div className="settings-actions">
        <button type="button" onClick={onAddSample} title="Add sample text">
          <Plus aria-hidden="true" size={14} />
          Sample
        </button>
        <button
          type="button"
          className="danger"
          onClick={onClearUnpinned}
          title="Clear unpinned history"
        >
          <Trash2 aria-hidden="true" size={14} />
          Clear
        </button>
      </div>
    </section>
  );
}
