import React from "react";
import { ShieldCheck, Trash2 } from "lucide-react";
import type { AuditEntry } from "../types/jarvis";

interface AuditLogPanelProps {
  logs: AuditEntry[];
  onClear: () => Promise<void>;
}

export const AuditLogPanel: React.FC<AuditLogPanelProps> = ({ logs, onClear }) => {
  return (
    <div className="glass-panel rounded-2xl p-6 space-y-4">
      <div className="flex items-center justify-between border-b border-cyan-500/20 pb-3">
        <div>
          <h2 className="text-base font-semibold text-cyan-200 flex items-center gap-2">
            <ShieldCheck className="w-4 h-4 text-cyan-400" /> Local Security Audit Log
          </h2>
          <p className="text-xs text-cyan-400/80">
            Sanitized local log of permission decisions. Never records passwords, tokens, or raw audio.
          </p>
        </div>
        <button
          onClick={onClear}
          className="px-3 py-1.5 rounded-lg border border-red-500/40 text-xs text-red-300 hover:bg-red-500/10 flex items-center gap-1.5 cursor-pointer"
        >
          <Trash2 className="w-3.5 h-3.5" /> Clear Logs
        </button>
      </div>

      <div className="space-y-2 max-h-96 overflow-y-auto pr-1 text-xs font-mono">
        {logs.length === 0 ? (
          <div className="text-cyan-400/60 text-center py-8">No audit entries recorded yet.</div>
        ) : (
          logs.map((entry) => (
            <div
              key={entry.id}
              className="bg-[#061328]/80 border border-cyan-500/15 rounded-xl px-4 py-2.5 flex flex-wrap items-center justify-between gap-2"
            >
              <div>
                <span className="text-cyan-400 mr-2">{entry.timestamp.slice(11, 19)}</span>
                <span className="text-cyan-100 font-semibold">{entry.action_category}</span>
                <span className="text-cyan-500 ml-2">L{entry.permission_level}</span>
              </div>
              <div className="flex items-center gap-2">
                <span
                  className={`px-2 py-0.5 rounded text-[11px] ${
                    entry.decision === "BLOCKED" || entry.decision === "BLOCK"
                      ? "bg-red-500/20 text-red-300"
                      : entry.decision.includes("CONFIRM")
                      ? "bg-amber-500/20 text-amber-300"
                      : "bg-emerald-500/20 text-emerald-300"
                  }`}
                >
                  {entry.decision}
                </span>
                <span className="text-cyan-300/80">{entry.result}</span>
              </div>
            </div>
          ))
        )}
      </div>
    </div>
  );
};
