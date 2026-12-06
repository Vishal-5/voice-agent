import React, { useState } from "react";
import { Download, Plus, Trash2 } from "lucide-react";
import type { MemoryItem } from "../types/jarvis";

interface MemoryPanelProps {
  items: MemoryItem[];
  onSave: (category: string, key: string, value: string) => Promise<void>;
  onDelete: (id: string) => Promise<void>;
  onClearAll: () => Promise<void>;
  onExport: () => Promise<string>;
}

export const MemoryPanel: React.FC<MemoryPanelProps> = ({
  items,
  onSave,
  onDelete,
  onClearAll,
  onExport,
}) => {
  const [category, setCategory] = useState("preference");
  const [key, setKey] = useState("");
  const [value, setValue] = useState("");
  const [exportPreview, setExportPreview] = useState<string | null>(null);

  const handleAdd = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!key.trim() || !value.trim()) return;
    await onSave(category, key.trim(), value.trim());
    setKey("");
    setValue("");
  };

  const handleExport = async () => {
    const json = await onExport();
    setExportPreview(json);
  };

  return (
    <div className="glass-panel rounded-2xl p-6 space-y-5">
      <div className="flex flex-wrap items-center justify-between gap-3 border-b border-cyan-500/20 pb-3">
        <div>
          <h2 className="text-base font-semibold text-cyan-200">Local SQLite Memory</h2>
          <p className="text-xs text-cyan-400/80">
            Transparent, user-editable local memory. Passwords and tokens are blocked from storage.
          </p>
        </div>
        <div className="flex gap-2">
          <button
            onClick={handleExport}
            className="px-3 py-1.5 rounded-lg border border-cyan-500/40 text-xs text-cyan-200 hover:bg-cyan-500/10 flex items-center gap-1.5 cursor-pointer"
          >
            <Download className="w-3.5 h-3.5" /> Export JSON
          </button>
          <button
            onClick={onClearAll}
            className="px-3 py-1.5 rounded-lg border border-red-500/40 text-xs text-red-300 hover:bg-red-500/10 flex items-center gap-1.5 cursor-pointer"
          >
            <Trash2 className="w-3.5 h-3.5" /> Clear All
          </button>
        </div>
      </div>

      <form onSubmit={handleAdd} className="grid grid-cols-1 md:grid-cols-4 gap-2.5">
        <select
          value={category}
          onChange={(e) => setCategory(e.target.value)}
          className="bg-[#061328] border border-cyan-500/30 rounded-xl px-3 py-2 text-xs text-cyan-100"
        >
          <option value="preference">Preference</option>
          <option value="shortcut">Shortcut</option>
          <option value="frequent_app">Frequent App</option>
          <option value="context">Context</option>
        </select>
        <input
          value={key}
          onChange={(e) => setKey(e.target.value)}
          placeholder="Key (e.g., editor)"
          className="bg-[#061328] border border-cyan-500/30 rounded-xl px-3 py-2 text-xs text-cyan-100"
        />
        <input
          value={value}
          onChange={(e) => setValue(e.target.value)}
          placeholder="Value (e.g., Notepad)"
          className="bg-[#061328] border border-cyan-500/30 rounded-xl px-3 py-2 text-xs text-cyan-100"
        />
        <button
          type="submit"
          className="bg-cyan-500/20 border border-cyan-400/50 rounded-xl px-3 py-2 text-xs font-semibold text-cyan-100 hover:bg-cyan-500/30 flex items-center justify-center gap-1.5 cursor-pointer"
        >
          <Plus className="w-3.5 h-3.5" /> Save Memory
        </button>
      </form>

      <div className="space-y-2 max-h-72 overflow-y-auto pr-1">
        {items.length === 0 ? (
          <div className="text-xs text-cyan-400/60 text-center py-6">
            No local memory entries stored.
          </div>
        ) : (
          items.map((item) => (
            <div
              key={item.id}
              className="flex items-center justify-between bg-[#061328]/80 border border-cyan-500/15 rounded-xl px-4 py-2.5 text-xs"
            >
              <div>
                <span className="text-cyan-400 font-mono uppercase mr-2">[{item.category}]</span>
                <span className="font-semibold text-cyan-100">{item.key}:</span>{" "}
                <span className="text-cyan-200/90">{item.value}</span>
              </div>
              <button
                onClick={() => onDelete(item.id)}
                className="text-red-400 hover:text-red-300 cursor-pointer"
                aria-label="Delete memory item"
              >
                <Trash2 className="w-3.5 h-3.5" />
              </button>
            </div>
          ))
        )}
      </div>

      {exportPreview && (
        <pre className="bg-[#040b18] border border-cyan-500/20 rounded-xl p-3 text-[11px] font-mono text-cyan-200 max-h-40 overflow-auto">
          {exportPreview}
        </pre>
      )}
    </div>
  );
};
