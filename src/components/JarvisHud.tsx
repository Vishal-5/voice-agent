import React from "react";
import { Mic, MicOff, ShieldAlert, Volume2 } from "lucide-react";

interface JarvisHudProps {
  listening: boolean;
  speaking: boolean;
  emergencyStopped: boolean;
  onlineMode: boolean;
  animationIntensity: "high" | "reduced" | "minimal";
  onToggleListening: () => void;
}

export const JarvisHud: React.FC<JarvisHudProps> = ({
  listening,
  speaking,
  emergencyStopped,
  onlineMode,
  animationIntensity,
  onToggleListening,
}) => {
  const animate = animationIntensity !== "minimal";
  const ringColor = emergencyStopped
    ? "border-red-500/80 shadow-[0_0_35px_rgba(239,68,68,0.45)]"
    : listening
    ? "border-cyan-300 shadow-[0_0_40px_rgba(34,211,238,0.55)]"
    : "border-cyan-500/50 shadow-[0_0_25px_rgba(6,182,212,0.25)]";

  return (
    <div className="glass-panel rounded-2xl p-6 flex flex-col items-center justify-center relative overflow-hidden">
      <div className="flex items-center justify-between w-full mb-4 text-xs tracking-widest uppercase">
        <span className="text-cyan-400/90 font-semibold">CORE VISUALIZER</span>
        <span
          className={`px-2.5 py-0.5 rounded-full border ${
            onlineMode
              ? "border-amber-400/50 bg-amber-500/10 text-amber-300"
              : "border-emerald-400/50 bg-emerald-500/10 text-emerald-300"
          }`}
        >
          {onlineMode ? "ONLINE MODE" : "100% OFFLINE"}
        </span>
      </div>

      {/* Circular JARVIS Core */}
      <div className="relative w-52 h-52 flex items-center justify-center my-2">
        <div
          className={`absolute inset-0 rounded-full border-2 border-dashed border-cyan-400/40 ${
            animate ? "hud-ring-outer" : ""
          }`}
        />
        <div
          className={`absolute inset-4 rounded-full border border-blue-400/50 ${
            animate ? "hud-ring-inner" : ""
          }`}
        />
        <button
          onClick={onToggleListening}
          disabled={emergencyStopped}
          aria-label={listening ? "Stop listening" : "Start listening"}
          className={`relative z-10 w-32 h-32 rounded-full border-2 flex flex-col items-center justify-center transition-all cursor-pointer bg-[#061329]/90 hover:bg-[#0a1d3d] ${ringColor}`}
        >
          {emergencyStopped ? (
            <ShieldAlert className="w-9 h-9 text-red-400 mb-1" />
          ) : speaking ? (
            <Volume2 className="w-9 h-9 text-cyan-300 mb-1 animate-pulse" />
          ) : listening ? (
            <Mic className="w-9 h-9 text-cyan-300 mb-1 animate-pulse" />
          ) : (
            <MicOff className="w-9 h-9 text-cyan-500/80 mb-1" />
          )}
          <span className="text-[11px] font-semibold tracking-widest text-cyan-200 uppercase">
            {emergencyStopped
              ? "HALTED"
              : speaking
              ? "SPEAKING"
              : listening
              ? "LISTENING"
              : "PUSH TO TALK"}
          </span>
        </button>
      </div>

      {/* Voice Waveform */}
      <div className="flex items-center justify-center gap-1.5 h-8 mt-3">
        {Array.from({ length: 16 }).map((_, idx) => (
          <span
            key={idx}
            style={{ animationDelay: `${idx * 70}ms` }}
            className={`w-1 rounded-full transition-all ${
              listening || speaking
                ? "h-7 bg-cyan-400 wave-bar"
                : "h-2 bg-cyan-700/50"
            }`}
          />
        ))}
      </div>
    </div>
  );
};
