import React from "react";
import { Activity, Battery, Cpu, HardDrive, MemoryStick, Wifi, WifiOff } from "lucide-react";
import type { AiStatus, RamBudgetStatus, SystemTelemetry } from "../types/jarvis";

interface SystemStatusPanelProps {
  telemetry: SystemTelemetry | null;
  ramBudget: RamBudgetStatus | null;
  aiStatus: AiStatus | null;
  clock: string;
}

export const SystemStatusPanel: React.FC<SystemStatusPanelProps> = ({
  telemetry,
  ramBudget,
  aiStatus,
  clock,
}) => {
  const ramPct = ramBudget?.usage_percent ?? 0;
  const ramColor =
    ramBudget?.pressure === "Critical"
      ? "bg-red-500"
      : ramBudget?.pressure === "High"
      ? "bg-amber-500"
      : "bg-cyan-400";

  return (
    <div className="glass-panel rounded-2xl p-5 flex flex-col gap-4">
      <div className="flex items-center justify-between border-b border-cyan-500/20 pb-2.5">
        <span className="text-xs font-semibold tracking-widest text-cyan-400 uppercase flex items-center gap-2">
          <Activity className="w-4 h-4" /> System Telemetry
        </span>
        <span className="font-mono text-xs text-cyan-200">{clock}</span>
      </div>

      <div className="grid grid-cols-2 gap-3 text-xs">
        <div className="bg-[#061328]/80 rounded-xl p-3 border border-cyan-500/15">
          <div className="text-cyan-400/80 flex items-center gap-1.5 mb-1">
            <Cpu className="w-3.5 h-3.5" /> CPU Load
          </div>
          <div className="text-lg font-mono font-semibold text-cyan-100">
            {telemetry ? `${telemetry.cpu_usage_percent.toFixed(1)}%` : "—"}
          </div>
        </div>

        <div className="bg-[#061328]/80 rounded-xl p-3 border border-cyan-500/15">
          <div className="text-cyan-400/80 flex items-center gap-1.5 mb-1">
            <Battery className="w-3.5 h-3.5" /> Battery
          </div>
          <div className="text-lg font-mono font-semibold text-cyan-100">
            {telemetry?.battery_percent != null
              ? `${telemetry.battery_percent}%${telemetry.battery_charging ? " ⚡" : ""}`
              : "AC Power"}
          </div>
        </div>

        <div className="bg-[#061328]/80 rounded-xl p-3 border border-cyan-500/15">
          <div className="text-cyan-400/80 flex items-center gap-1.5 mb-1">
            <HardDrive className="w-3.5 h-3.5" /> Disk
          </div>
          <div className="text-sm font-mono font-semibold text-cyan-100">
            {telemetry ? `${telemetry.disk_used_gb} / ${telemetry.disk_total_gb} GB` : "—"}
          </div>
        </div>

        <div className="bg-[#061328]/80 rounded-xl p-3 border border-cyan-500/15">
          <div className="text-cyan-400/80 flex items-center gap-1.5 mb-1">
            {telemetry?.network_online ? (
              <Wifi className="w-3.5 h-3.5 text-emerald-400" />
            ) : (
              <WifiOff className="w-3.5 h-3.5 text-slate-400" />
            )}
            Network Link
          </div>
          <div className="text-sm font-mono font-semibold text-cyan-100">
            {telemetry?.network_online ? "Connected" : "Disconnected"}
          </div>
        </div>
      </div>

      {/* 3 GB Hard RAM Ceiling Monitor */}
      <div className="bg-[#061328]/80 rounded-xl p-3.5 border border-cyan-500/20">
        <div className="flex items-center justify-between text-xs mb-1.5">
          <span className="text-cyan-300 flex items-center gap-1.5 font-medium">
            <MemoryStick className="w-3.5 h-3.5" /> JARVIS RAM Ceiling (3 GB Max)
          </span>
          <span className="font-mono text-cyan-100">
            {ramBudget ? `${ramBudget.app_ram_mb} / ${ramBudget.budget_mb} MB` : "—"}
          </span>
        </div>
        <div className="w-full h-2 bg-slate-800 rounded-full overflow-hidden">
          <div
            className={`h-full transition-all duration-500 ${ramColor}`}
            style={{ width: `${Math.min(100, ramPct)}%` }}
          />
        </div>
        <div className="flex justify-between text-[11px] text-cyan-400/75 mt-1.5">
          <span>Pressure: {ramBudget?.pressure ?? "Normal"}</span>
          <span>Model: {aiStatus ? `${aiStatus.model_ram_mb} MB` : "0 MB"}</span>
        </div>
      </div>

      {/* Local AI Engine Status */}
      <div className="bg-[#061328]/80 rounded-xl p-3 border border-cyan-500/15 text-xs">
        <div className="text-cyan-400/80 mb-0.5">Local AI Engine</div>
        <div className="font-mono text-cyan-100 truncate">
          {aiStatus?.model_name ?? "Deterministic Router"}
        </div>
        <div className="text-[11px] text-cyan-300/70 mt-0.5">
          State:{" "}
          {typeof aiStatus?.state === "string"
            ? aiStatus.state
            : "Error"}{" "}
          · Ctx: {aiStatus?.active_context_size ?? 2048}
        </div>
      </div>
    </div>
  );
};
