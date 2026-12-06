import React, { useState } from "react";
import { Save } from "lucide-react";
import type { JarvisSettings } from "../types/jarvis";

interface SettingsPanelProps {
  settings: JarvisSettings;
  onSave: (updated: JarvisSettings) => Promise<void>;
}

export const SettingsPanel: React.FC<SettingsPanelProps> = ({ settings, onSave }) => {
  const [draft, setDraft] = useState<JarvisSettings>(settings);
  const [savedNotice, setSavedNotice] = useState(false);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    await onSave(draft);
    setSavedNotice(true);
    setTimeout(() => setSavedNotice(false), 2000);
  };

  return (
    <form onSubmit={handleSubmit} className="glass-panel rounded-2xl p-6 space-y-5 text-xs">
      <div className="flex items-center justify-between border-b border-cyan-500/20 pb-3">
        <div>
          <h2 className="text-base font-semibold text-cyan-200">JARVIS Configuration</h2>
          <p className="text-cyan-400/80">
            All security bounds and the 3 GB (3072 MB) RAM ceiling are enforced by the Rust backend.
          </p>
        </div>
        <button
          type="submit"
          className="px-4 py-2 rounded-xl bg-cyan-500/20 border border-cyan-400/50 text-cyan-100 hover:bg-cyan-500/30 font-semibold flex items-center gap-1.5 cursor-pointer"
        >
          <Save className="w-4 h-4" /> {savedNotice ? "Saved!" : "Save Settings"}
        </button>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        <label className="space-y-1">
          <span className="text-cyan-300">Local Model Name (Ollama / GGUF)</span>
          <input
            value={draft.ai_model_name}
            onChange={(e) => setDraft({ ...draft, ai_model_name: e.target.value })}
            className="w-full bg-[#061328] border border-cyan-500/30 rounded-xl px-3 py-2 text-cyan-100"
          />
        </label>

        <label className="space-y-1">
          <span className="text-cyan-300">Ollama Endpoint (Localhost Only)</span>
          <input
            value={draft.ollama_url}
            onChange={(e) => setDraft({ ...draft, ollama_url: e.target.value })}
            className="w-full bg-[#061328] border border-cyan-500/30 rounded-xl px-3 py-2 text-cyan-100"
          />
        </label>

        <label className="space-y-1">
          <span className="text-cyan-300">RAM Budget (MB, max 3072)</span>
          <input
            type="number"
            min={512}
            max={3072}
            value={draft.ram_budget_mb}
            onChange={(e) => setDraft({ ...draft, ram_budget_mb: Number(e.target.value) })}
            className="w-full bg-[#061328] border border-cyan-500/30 rounded-xl px-3 py-2 text-cyan-100"
          />
        </label>

        <label className="space-y-1">
          <span className="text-cyan-300">Context Size (256–4096)</span>
          <input
            type="number"
            min={256}
            max={4096}
            value={draft.ai_context_size}
            onChange={(e) => setDraft({ ...draft, ai_context_size: Number(e.target.value) })}
            className="w-full bg-[#061328] border border-cyan-500/30 rounded-xl px-3 py-2 text-cyan-100"
          />
        </label>

        <label className="space-y-1">
          <span className="text-cyan-300">Offline STT Engine</span>
          <select
            value={draft.stt_engine}
            onChange={(e) => setDraft({ ...draft, stt_engine: e.target.value })}
            className="w-full bg-[#061328] border border-cyan-500/30 rounded-xl px-3 py-2 text-cyan-100"
          >
            <option value="vosk">Vosk (Fast, ~50 MB RAM)</option>
            <option value="whisper">whisper.cpp (Higher Accuracy)</option>
          </select>
        </label>

        <label className="space-y-1">
          <span className="text-cyan-300">Wake Word</span>
          <input
            value={draft.wake_word}
            onChange={(e) => setDraft({ ...draft, wake_word: e.target.value })}
            className="w-full bg-[#061328] border border-cyan-500/30 rounded-xl px-3 py-2 text-cyan-100"
          />
        </label>

        <label className="space-y-1 md:col-span-2">
          <span className="text-cyan-300">Approved Directories (one per line)</span>
          <textarea
            rows={3}
            value={draft.approved_directories.join("\n")}
            onChange={(e) =>
              setDraft({
                ...draft,
                approved_directories: e.target.value
                  .split("\n")
                  .map((s) => s.trim())
                  .filter(Boolean),
              })
            }
            className="w-full bg-[#061328] border border-cyan-500/30 rounded-xl px-3 py-2 text-cyan-100 font-mono"
          />
        </label>

        <label className="space-y-1 md:col-span-2">
          <span className="text-cyan-300">Website Allowlist (one domain per line)</span>
          <textarea
            rows={3}
            value={draft.website_allowlist.join("\n")}
            onChange={(e) =>
              setDraft({
                ...draft,
                website_allowlist: e.target.value
                  .split("\n")
                  .map((s) => s.trim())
                  .filter(Boolean),
              })
            }
            className="w-full bg-[#061328] border border-cyan-500/30 rounded-xl px-3 py-2 text-cyan-100 font-mono"
          />
        </label>
      </div>

      <div className="flex flex-wrap gap-6 pt-2">
        <label className="flex items-center gap-2 cursor-pointer">
          <input
            type="checkbox"
            checked={draft.online_mode}
            onChange={(e) => setDraft({ ...draft, online_mode: e.target.checked })}
          />
          <span>Enable Online Mode (explicit web/cloud tasks)</span>
        </label>

        <label className="flex items-center gap-2 cursor-pointer">
          <input
            type="checkbox"
            checked={draft.logging_enabled}
            onChange={(e) => setDraft({ ...draft, logging_enabled: e.target.checked })}
          />
          <span>Enable Local Audit Logging</span>
        </label>
      </div>
    </form>
  );
};
