import React from "react";
import { AlertTriangle, Check, X } from "lucide-react";
import type { ActionPlan } from "../types/jarvis";

interface ConfirmationModalProps {
  plan: ActionPlan | null;
  onDecision: (approved: boolean) => void;
}

export const ConfirmationModal: React.FC<ConfirmationModalProps> = ({ plan, onDecision }) => {
  if (!plan) return null;

  return (
    <div className="fixed inset-0 z-50 bg-black/70 backdrop-blur-sm flex items-center justify-center p-4">
      <div className="glass-panel max-w-lg w-full rounded-2xl p-6 border-amber-400/50 shadow-[0_0_40px_rgba(245,158,11,0.25)]">
        <div className="flex items-center gap-3 text-amber-300 mb-3">
          <AlertTriangle className="w-6 h-6 shrink-0" />
          <h2 className="text-lg font-semibold tracking-wide">
            Security Confirmation Required
          </h2>
        </div>

        <p className="text-sm text-cyan-100/90 mb-4">
          This action is classified as <strong>{plan.permission_level}</strong> (Risk:{" "}
          <span className="text-amber-300 font-semibold">{plan.risk}</span>). Review the
          structured action plan before authorizing execution:
        </p>

        <div className="bg-[#040b18] rounded-xl p-4 border border-cyan-500/20 text-xs font-mono space-y-1.5 mb-5">
          <div>
            <span className="text-cyan-400">Action:</span> {plan.action.type}
          </div>
          <div>
            <span className="text-cyan-400">Preview:</span> {plan.preview_summary}
          </div>
          <div>
            <span className="text-cyan-400">Online Required:</span>{" "}
            {plan.requires_online ? "Yes" : "No (Local)"}
          </div>
        </div>

        <div className="flex justify-end gap-3">
          <button
            onClick={() => onDecision(false)}
            className="px-4 py-2 rounded-xl border border-slate-600 text-slate-200 hover:bg-slate-800 text-sm flex items-center gap-1.5 cursor-pointer"
          >
            <X className="w-4 h-4" /> Cancel
          </button>
          <button
            onClick={() => onDecision(true)}
            className="px-4 py-2 rounded-xl bg-amber-500/20 border border-amber-400/60 text-amber-200 hover:bg-amber-500/30 text-sm font-semibold flex items-center gap-1.5 cursor-pointer"
          >
            <Check className="w-4 h-4" /> Approve & Execute
          </button>
        </div>
      </div>
    </div>
  );
};
