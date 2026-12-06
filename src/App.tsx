import React, { useEffect, useState } from "react";
import {
  Database,
  Globe,
  Lock,
  OctagonX,
  RotateCcw,
  Send,
  Settings,
  Shield,
  Terminal,
} from "lucide-react";
import { AuditLogPanel } from "./components/AuditLogPanel";
import { ConfirmationModal } from "./components/ConfirmationModal";
import { JarvisHud } from "./components/JarvisHud";
import { MemoryPanel } from "./components/MemoryPanel";
import { SettingsPanel } from "./components/SettingsPanel";
import { SystemStatusPanel } from "./components/SystemStatusPanel";
import { jarvisApi } from "./services/jarvisBridge";
import type {
  ActionPlan,
  AiStatus,
  AuditEntry,
  CommandHistoryItem,
  JarvisSettings,
  MemoryItem,
  RamBudgetStatus,
  SystemTelemetry,
  VoiceStatus,
} from "./types/jarvis";

type Tab = "console" | "memory" | "audit" | "settings";

export const App: React.FC = () => {
  const [tab, setTab] = useState<Tab>("console");
  const [input, setInput] = useState("");
  const [busy, setBusy] = useState(false);
  const [emergencyStopped, setEmergencyStopped] = useState(false);
  const [history, setHistory] = useState<CommandHistoryItem[]>([]);
  const [pendingPlan, setPendingPlan] = useState<ActionPlan | null>(null);

  const [telemetry, setTelemetry] = useState<SystemTelemetry | null>(null);
  const [ramBudget, setRamBudget] = useState<RamBudgetStatus | null>(null);
  const [aiStatus, setAiStatus] = useState<AiStatus | null>(null);
  const [voiceStatus, setVoiceStatus] = useState<VoiceStatus | null>(null);
  const [settings, setSettings] = useState<JarvisSettings | null>(null);
  const [auditLogs, setAuditLogs] = useState<AuditEntry[]>([]);
  const [memoryItems, setMemoryItems] = useState<MemoryItem[]>([]);
  const [clock, setClock] = useState<string>(() => new Date().toLocaleTimeString());

  const refreshTelemetry = async () => {
    const [t, r, a, v] = await Promise.all([
      jarvisApi.getTelemetry(),
      jarvisApi.getRamBudget(),
      jarvisApi.getAiStatus(),
      jarvisApi.getVoiceStatus(),
    ]);
    setTelemetry(t);
    setRamBudget(r);
    setAiStatus(a);
    setVoiceStatus(v);
  };

  useEffect(() => {
    jarvisApi.getSettings().then(setSettings);
    jarvisApi.getAuditLogs().then(setAuditLogs);
    jarvisApi.listMemory().then(setMemoryItems);
    refreshTelemetry();

    const sysTimer = setInterval(refreshTelemetry, 4000);
    const clkTimer = setInterval(() => setClock(new Date().toLocaleTimeString()), 1000);
    return () => {
      clearInterval(sysTimer);
      clearInterval(clkTimer);
    };
  }, []);

  const executeCommand = async (text: string) => {
    const trimmed = text.trim();
    if (!trimmed || busy || emergencyStopped) return;
    setBusy(true);
    try {
      const response = await jarvisApi.submitCommand(trimmed);
      if (response.status === "NEEDS_CONFIRMATION") {
        setPendingPlan(response.plan);
      }
      setHistory((prev) =>
        [
          {
            id: crypto.randomUUID(),
            timestamp: new Date().toLocaleTimeString(),
            input: trimmed,
            response,
          },
          ...prev,
        ].slice(0, 200)
      );
      setInput("");
      jarvisApi.getAuditLogs().then(setAuditLogs);
    } finally {
      setBusy(false);
    }
  };

  const handleConfirmDecision = async (approved: boolean) => {
    if (!pendingPlan) return;
    const plan = pendingPlan;
    setPendingPlan(null);
    const response = await jarvisApi.confirmAction(plan.id, approved);
    setHistory((prev) =>
      [
        {
          id: crypto.randomUUID(),
          timestamp: new Date().toLocaleTimeString(),
          input: `[Confirmation] ${plan.preview_summary}`,
          response,
        },
        ...prev,
      ].slice(0, 200)
    );
    jarvisApi.getAuditLogs().then(setAuditLogs);
  };

  const handleToggleMode = async () => {
    if (!settings) return;
    const updated = await jarvisApi.updateSettings({
      ...settings,
      online_mode: !settings.online_mode,
    });
    setSettings(updated);
  };

  const handleEmergencyStop = async () => {
    if (emergencyStopped) {
      const state = await jarvisApi.resetEmergencyStop();
      setEmergencyStopped(state);
    } else {
      const state = await jarvisApi.triggerEmergencyStop();
      setEmergencyStopped(state);
      setPendingPlan(null);
    }
    refreshTelemetry();
  };

  return (
    <div className="min-h-screen flex flex-col p-4 md:p-6 gap-4 max-w-[1440px] mx-auto">
      {/* Header */}
      <header className="glass-panel rounded-2xl px-5 py-3.5 flex flex-wrap items-center justify-between gap-4">
        <div className="flex items-center gap-3">
          <div className="w-3 h-3 rounded-full bg-cyan-400 shadow-[0_0_12px_#22d3ee]" />
          <div>
            <h1 className="text-lg font-bold tracking-[0.2em] text-cyan-200">
              J.A.R.V.I.S.
            </h1>
            <p className="text-[11px] text-cyan-400/80 tracking-wider">
              LOCAL-FIRST SECURE WINDOWS ASSISTANT
            </p>
          </div>
        </div>

        <nav className="flex items-center gap-2 text-xs">
          {(
            [
              ["console", "Console", Terminal],
              ["memory", "Memory", Database],
              ["audit", "Audit Logs", Shield],
              ["settings", "Settings", Settings],
            ] as const
          ).map(([id, label, Icon]) => (
            <button
              key={id}
              onClick={() => setTab(id)}
              className={`px-3.5 py-2 rounded-xl flex items-center gap-1.5 transition cursor-pointer ${
                tab === id
                  ? "bg-cyan-500/20 border border-cyan-400/60 text-cyan-100"
                  : "border border-transparent text-cyan-400/80 hover:bg-cyan-500/10"
              }`}
            >
              <Icon className="w-3.5 h-3.5" />
              {label}
            </button>
          ))}
        </nav>

        <div className="flex items-center gap-2.5">
          <button
            onClick={handleToggleMode}
            className={`px-3.5 py-2 rounded-xl text-xs font-semibold border flex items-center gap-1.5 cursor-pointer ${
              settings?.online_mode
                ? "border-amber-400/50 bg-amber-500/15 text-amber-200"
                : "border-emerald-400/50 bg-emerald-500/15 text-emerald-200"
            }`}
          >
            {settings?.online_mode ? (
              <>
                <Globe className="w-3.5 h-3.5" /> Online Mode
              </>
            ) : (
              <>
                <Lock className="w-3.5 h-3.5" /> Offline Mode
              </>
            )}
          </button>

          <button
            onClick={handleEmergencyStop}
            className={`px-3.5 py-2 rounded-xl text-xs font-bold border flex items-center gap-1.5 cursor-pointer ${
              emergencyStopped
                ? "border-cyan-400/60 bg-cyan-500/20 text-cyan-200"
                : "border-red-500/70 bg-red-500/20 text-red-200 hover:bg-red-500/30"
            }`}
          >
            {emergencyStopped ? (
              <>
                <RotateCcw className="w-3.5 h-3.5" /> Resume
              </>
            ) : (
              <>
                <OctagonX className="w-3.5 h-3.5" /> STOP
              </>
            )}
          </button>
        </div>
      </header>

      {/* Main Content */}
      {tab === "console" && (
        <div className="grid grid-cols-1 lg:grid-cols-12 gap-4 flex-1">
          {/* Left: HUD & Quick Actions */}
          <div className="lg:col-span-4 flex flex-col gap-4">
            <JarvisHud
              listening={voiceStatus?.listening ?? false}
              speaking={voiceStatus?.speaking ?? false}
              emergencyStopped={emergencyStopped}
              onlineMode={settings?.online_mode ?? false}
              animationIntensity={settings?.animation_intensity ?? "high"}
              onToggleListening={async () => {
                const next = await jarvisApi.toggleListening(!(voiceStatus?.listening ?? false));
                setVoiceStatus(next);
              }}
            />

            <div className="glass-panel rounded-2xl p-4 space-y-2.5">
              <div className="text-[11px] font-semibold tracking-widest text-cyan-400 uppercase">
                Quick Local Commands
              </div>
              <div className="grid grid-cols-2 gap-2 text-xs">
                {[
                  "System status",
                  "Open Calculator",
                  "Open Notepad",
                  "Running apps",
                ].map((cmd) => (
                  <button
                    key={cmd}
                    onClick={() => executeCommand(cmd)}
                    className="bg-[#061328]/90 hover:bg-cyan-500/15 border border-cyan-500/20 rounded-xl px-3 py-2 text-left text-cyan-200 transition cursor-pointer"
                  >
                    {cmd}
                  </button>
                ))}
              </div>
            </div>
          </div>

          {/* Center: Command Console & Action Plan Stream */}
          <div className="lg:col-span-5 glass-panel rounded-2xl p-5 flex flex-col justify-between gap-4">
            <div className="space-y-3 overflow-y-auto max-h-[480px] pr-1">
              {history.length === 0 ? (
                <div className="text-center py-16 text-xs text-cyan-400/70 space-y-2">
                  <p className="text-sm text-cyan-200 font-semibold">
                    J.A.R.V.I.S. Ready — Local-First Mode
                  </p>
                  <p>
                    Type a command below or press the HUD core for voice input.
                  </p>
                </div>
              ) : (
                history.map((item) => (
                  <div
                    key={item.id}
                    className="bg-[#061328]/85 border border-cyan-500/20 rounded-xl p-3.5 text-xs space-y-1.5"
                  >
                    <div className="flex items-center justify-between text-[11px] text-cyan-400/80">
                      <span className="font-semibold text-cyan-200">&gt; {item.input}</span>
                      <span>{item.timestamp}</span>
                    </div>
                    <div className="text-cyan-100 whitespace-pre-wrap">{item.response.message}</div>
                    <div className="flex items-center gap-2 pt-1 text-[10px] font-mono">
                      <span className="px-2 py-0.5 rounded bg-cyan-500/15 text-cyan-300">
                        {item.response.plan.action.type}
                      </span>
                      <span className="px-2 py-0.5 rounded bg-blue-500/15 text-blue-300">
                        {item.response.plan.permission_level}
                      </span>
                      <span
                        className={`px-2 py-0.5 rounded ${
                          item.response.status === "BLOCKED"
                            ? "bg-red-500/20 text-red-300"
                            : item.response.status === "NEEDS_CONFIRMATION"
                            ? "bg-amber-500/20 text-amber-300"
                            : "bg-emerald-500/20 text-emerald-300"
                        }`}
                      >
                        {item.response.status}
                      </span>
                    </div>
                  </div>
                ))
              )}
            </div>

            <form
              onSubmit={(e) => {
                e.preventDefault();
                executeCommand(input);
              }}
              className="flex gap-2"
            >
              <input
                value={input}
                onChange={(e) => setInput(e.target.value)}
                disabled={emergencyStopped}
                placeholder={
                  emergencyStopped
                    ? "Emergency Stop active — click Resume to continue"
                    : "Enter a command (e.g., 'System status', 'Open Notepad', 'Search files budget')..."
                }
                className="flex-1 bg-[#061328] border border-cyan-500/35 rounded-xl px-4 py-2.5 text-xs text-cyan-100 placeholder:text-cyan-500/60 focus:outline-none focus:border-cyan-300"
              />
              <button
                type="submit"
                disabled={busy || emergencyStopped}
                className="px-4 py-2.5 rounded-xl bg-cyan-500/25 border border-cyan-400/60 text-cyan-100 hover:bg-cyan-500/35 text-xs font-semibold flex items-center gap-1.5 cursor-pointer disabled:opacity-50"
              >
                <Send className="w-3.5 h-3.5" /> Run
              </button>
            </form>
          </div>

          {/* Right: Telemetry & 3 GB RAM Monitor */}
          <div className="lg:col-span-3">
            <SystemStatusPanel
              telemetry={telemetry}
              ramBudget={ramBudget}
              aiStatus={aiStatus}
              clock={clock}
            />
          </div>
        </div>
      )}

      {tab === "memory" && (
        <MemoryPanel
          items={memoryItems}
          onSave={async (cat, k, v) => {
            await jarvisApi.saveMemoryItem(cat, k, v);
            setMemoryItems(await jarvisApi.listMemory());
          }}
          onDelete={async (id) => {
            await jarvisApi.deleteMemoryItem(id);
            setMemoryItems(await jarvisApi.listMemory());
          }}
          onClearAll={async () => {
            await jarvisApi.clearAllMemory();
            setMemoryItems([]);
          }}
          onExport={() => jarvisApi.exportMemory()}
        />
      )}

      {tab === "audit" && (
        <AuditLogPanel
          logs={auditLogs}
          onClear={async () => {
            await jarvisApi.clearAuditLogs();
            setAuditLogs([]);
          }}
        />
      )}

      {tab === "settings" && settings && (
        <SettingsPanel
          settings={settings}
          onSave={async (updated) => {
            const saved = await jarvisApi.updateSettings(updated);
            setSettings(saved);
          }}
        />
      )}

      <ConfirmationModal plan={pendingPlan} onDecision={handleConfirmDecision} />
    </div>
  );
};

export default App;
