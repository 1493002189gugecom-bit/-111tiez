import { useEffect, useState } from "react";
import { Check, X } from "lucide-react";
import type { AiSettings, AiSettingsInput } from "../../shared/types";

interface Props {
  settings: AiSettings | null;
  busy: boolean;
  error: string | null;
  onClose: () => void;
  onConnect: (input: AiSettingsInput) => void;
}

const defaults = {
  deepseek: {
    base_url: "https://api.deepseek.com",
    model: "deepseek-chat",
  },
  openai: {
    base_url: "https://api.openai.com/v1",
    model: "gpt-5-nano",
  },
  custom: {
    base_url: "",
    model: "",
  },
};

export function AiSettingsDialog({ settings, busy, error, onClose, onConnect }: Props) {
  const [provider, setProvider] = useState(settings?.provider ?? "deepseek");
  const [baseUrl, setBaseUrl] = useState(settings?.base_url ?? defaults.deepseek.base_url);
  const [model, setModel] = useState(settings?.model ?? defaults.deepseek.model);
  const [language, setLanguage] = useState(settings?.language ?? "zh");
  const [apiKey, setApiKey] = useState("");

  useEffect(() => {
    if (!settings) {
      return;
    }
    setProvider(settings.provider);
    setBaseUrl(settings.base_url);
    setModel(settings.model);
    setLanguage(settings.language);
  }, [settings]);

  function handleProviderChange(nextProvider: string) {
    setProvider(nextProvider);
    const nextDefaults = defaults[nextProvider as keyof typeof defaults];
    if (nextDefaults) {
      setBaseUrl(nextDefaults.base_url);
      setModel(nextDefaults.model);
    }
  }

  return (
    <div className="modal-backdrop" role="presentation">
      <section className="modal-panel" role="dialog" aria-modal="true" aria-label="AI settings">
        <div className="modal-header">
          <div>
            <h2>AI Settings</h2>
            <p>{settings?.api_key_configured ? "Connected key saved" : "No API key connected"}</p>
          </div>
          <button type="button" className="icon-button" onClick={onClose} aria-label="Close">
            <X aria-hidden="true" size={16} />
          </button>
        </div>

        <label className="settings-field">
          <span>Provider</span>
          <select value={provider} onChange={(event) => handleProviderChange(event.target.value)}>
            <option value="deepseek">DeepSeek</option>
            <option value="openai">OpenAI</option>
            <option value="custom">Custom compatible</option>
          </select>
        </label>

        <label className="settings-field">
          <span>Base URL</span>
          <input value={baseUrl} onChange={(event) => setBaseUrl(event.target.value)} />
        </label>

        <label className="settings-field">
          <span>Model</span>
          <input value={model} onChange={(event) => setModel(event.target.value)} />
        </label>

        <label className="settings-field">
          <span>Summary language</span>
          <select value={language} onChange={(event) => setLanguage(event.target.value)}>
            <option value="zh">中文</option>
            <option value="en">English</option>
          </select>
        </label>

        <label className="settings-field">
          <span>API Key</span>
          <input
            value={apiKey}
            onChange={(event) => setApiKey(event.target.value)}
            placeholder={settings?.api_key_configured ? "Enter a new key to replace" : "sk-..."}
            type="password"
          />
        </label>

        {error ? <p className="modal-error">{error}</p> : null}

        <div className="modal-actions">
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          <button
            type="button"
            onClick={() =>
              onConnect({
                provider,
                base_url: baseUrl,
                model,
                language,
                api_key: apiKey,
              })
            }
            disabled={busy}
          >
            <Check aria-hidden="true" size={14} />
            {busy ? "Connecting" : "Connect"}
          </button>
        </div>
      </section>
    </div>
  );
}
