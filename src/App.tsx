import { FormEvent, KeyboardEvent, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type NotionSettings = {
  apiKey: string;
  databaseId: string;
  dataSourceId: string;
};

type SaveStatus =
  | { kind: "idle"; message: "" }
  | { kind: "success"; message: string }
  | { kind: "error"; message: string };

const SETTINGS_KEY = "notion-quick-memo-settings";

const emptySettings: NotionSettings = {
  apiKey: "",
  databaseId: "",
  dataSourceId: "",
};

function loadSettings(): NotionSettings {
  try {
    const savedSettings = window.localStorage.getItem(SETTINGS_KEY);
    return savedSettings ? { ...emptySettings, ...JSON.parse(savedSettings) } : emptySettings;
  } catch {
    return emptySettings;
  }
}

function App() {
  const [title, setTitle] = useState("");
  const [content, setContent] = useState("");
  const [settings, setSettings] = useState<NotionSettings>(() => loadSettings());
  const [isSettingsOpen, setIsSettingsOpen] = useState(false);
  const [isSaving, setIsSaving] = useState(false);
  const [status, setStatus] = useState<SaveStatus>({
    kind: "idle",
    message: "",
  });

  const saveMemo = async () => {
    if (isSaving) {
      return;
    }

    const trimmedTitle = title.trim();

    if (!trimmedTitle) {
      setStatus({ kind: "error", message: "Add a title before saving." });
      return;
    }

    setIsSaving(true);
    setStatus({ kind: "idle", message: "" });

    try {
      await invoke("create_notion_page", {
        title: trimmedTitle,
        content: content.trim(),
        apiKey: settings.apiKey.trim() || null,
        databaseId: settings.databaseId.trim() || null,
        dataSourceId: settings.dataSourceId.trim() || null,
      });

      setTitle("");
      setContent("");
      setStatus({ kind: "success", message: "Saved to Notion." });
    } catch (error) {
      setStatus({
        kind: "error",
        message: error instanceof Error ? error.message : String(error),
      });
    } finally {
      setIsSaving(false);
    }
  };

  const handleSubmit = (event: FormEvent) => {
    event.preventDefault();
    void saveMemo();
  };

  const handleKeyDown = (event: KeyboardEvent) => {
    if (event.metaKey && event.key === "Enter") {
      event.preventDefault();
      void saveMemo();
    }
  };

  const updateSetting = (key: keyof NotionSettings, value: string) => {
    const nextSettings = { ...settings, [key]: value };
    setSettings(nextSettings);
    window.localStorage.setItem(SETTINGS_KEY, JSON.stringify(nextSettings));
  };

  return (
    <main className="app" onKeyDown={handleKeyDown}>
      <form className="memo-form" onSubmit={handleSubmit}>
        <header className="app-header">
          <div>
            <p className="eyebrow">Notion Quick Memo</p>
            <h1>New memo</h1>
          </div>
          <button
            className="icon-button"
            type="button"
            aria-label="Settings"
            onClick={() => setIsSettingsOpen((isOpen) => !isOpen)}
          >
            Set
          </button>
        </header>

        {isSettingsOpen ? (
          <section className="settings-panel" aria-label="Notion settings">
            <label>
              <span>Notion API key</span>
              <input
                value={settings.apiKey}
                onChange={(event) => updateSetting("apiKey", event.target.value)}
                placeholder="secret_..."
                type="password"
              />
            </label>

            <label>
              <span>Database ID</span>
              <input
                value={settings.databaseId}
                onChange={(event) => updateSetting("databaseId", event.target.value)}
                placeholder="xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx"
              />
            </label>

            <label>
              <span>Data source ID</span>
              <input
                value={settings.dataSourceId}
                onChange={(event) => updateSetting("dataSourceId", event.target.value)}
                placeholder="xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx"
              />
            </label>
          </section>
        ) : null}

        <label>
          <span>Title</span>
          <input
            autoFocus
            value={title}
            onChange={(event) => setTitle(event.target.value)}
            placeholder="Something worth remembering"
          />
        </label>

        <label>
          <span>Content</span>
          <textarea
            value={content}
            onChange={(event) => setContent(event.target.value)}
            placeholder="Write the first paragraph..."
            rows={8}
          />
        </label>

        <div className="actions">
          <p aria-live="polite" className={`status ${status.kind}`}>
            {status.message}
          </p>
          <button type="submit" disabled={isSaving}>
            {isSaving ? "Saving..." : "Save"}
          </button>
        </div>
      </form>
    </main>
  );
}

export default App;
