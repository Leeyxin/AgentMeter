import React, { useEffect, useState } from "react";
import { Activity, Maximize2 } from "lucide-react";
import { api } from "@/lib/api";
import { isProviderAvailable, providerKey } from "@/lib/format";
import { useI18n } from "@/lib/i18n";
import { useHudTheme } from "@/lib/theme";
import type { DashboardSnapshot } from "@/types/agentmeter";

/**
 * Razor-thin transparent draggable Floating Telemetry Strip (`?mode=mini`).
 * Designed to dock neatly against any screen edge while coding with zero clutter.
 */
export const MiniHudBar: React.FC = () => {
  const { t } = useI18n();
  const { palette } = useHudTheme();
  const [snapshot, setSnapshot] = useState<DashboardSnapshot | null>(null);

  useEffect(() => {
    document.documentElement.classList.add("mini-mode");
    let active = true;
    const load = async () => {
      try {
        const snap = await api.getDashboardSnapshot();
        if (active) setSnapshot(snap);
      } catch {
        // ignore transient poll error
      }
    };
    load();
    const timer = window.setInterval(load, 8000);
    return () => {
      active = false;
      window.clearInterval(timer);
      document.documentElement.classList.remove("mini-mode");
    };
  }, []);

  const visible = (snapshot?.providers ?? []).filter(isProviderAvailable).slice(0, 2);

  const handleMouseDown = (e: React.MouseEvent<HTMLDivElement>) => {
    if (e.button !== 0) return;
    const target = e.target as HTMLElement | null;
    if (target?.closest("button, a, [role='button']")) return;
    void api.startWindowDragging();
  };

  return (
    <div
      onMouseDown={handleMouseDown}
      data-tauri-drag-region
      className="flex h-full w-full cursor-grab active:cursor-grabbing items-center justify-between gap-2 rounded-full border border-white/15 bg-[#060912]/90 px-3 shadow-[0_8px_24px_rgba(0,0,0,0.65),inset_0_1px_0_rgba(255,255,255,0.12)] backdrop-blur-xl select-none"
    >
      <div data-tauri-drag-region className="flex items-center gap-1.5">
        <Activity className="h-3.5 w-3.5 animate-pulse" style={{ color: palette.primary }} />
        <svg viewBox="0 0 42 14" className="h-3.5 w-9 overflow-visible">
          <polyline
            points="0,7 10,7 14,2 18,12 22,4 26,7 42,7"
            fill="none"
            stroke={palette.primary}
            strokeWidth="1.6"
            strokeLinecap="round"
            strokeLinejoin="round"
            className="animate-pulse-wave"
          />
        </svg>
      </div>

      <div data-tauri-drag-region className="flex items-center gap-2.5 font-mono-hud text-[11px]">
        {visible.length === 0 ? (
          <span className="text-[10px] font-semibold tracking-wider text-slate-400">
            {t.standby}
          </span>
        ) : (
          visible.map((p) => {
            const isCodex = providerKey(p.provider) === "codex";
            const rem = p.primary_remaining_percent;
            const color =
              rem != null && rem <= 20
                ? "#ff4d79"
                : isCodex
                  ? palette.codexPrimary
                  : palette.primary;
            return (
              <div key={providerKey(p.provider)} className="flex items-center gap-1.5">
                <span className="text-[10px] font-bold text-slate-400">{p.short_label}</span>
                <span className="font-bold" style={{ color }}>
                  {rem != null ? `${Math.round(rem)}%` : "--"}
                </span>
                <div className="h-1.5 w-8 overflow-hidden rounded-full bg-slate-800">
                  <div
                    className="h-full rounded-full transition-all duration-500"
                    style={{
                      width: `${Math.max(0, Math.min(100, rem ?? 0))}%`,
                      backgroundColor: color,
                    }}
                  />
                </div>
              </div>
            );
          })
        )}
      </div>

      <button
        type="button"
        onClick={() => api.showMainHud()}
        title={t.miniExpandTitle}
        className="rounded-full border border-white/10 bg-white/5 p-1 text-slate-300 transition hover:border-white/25 hover:text-white"
      >
        <Maximize2 className="h-3 w-3" />
      </button>
    </div>
  );
};
