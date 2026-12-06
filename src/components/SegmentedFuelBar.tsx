import React from "react";
import { Clock } from "lucide-react";
import { HudTooltip } from "@/components/HudTooltip";
import { formatResetCountdown } from "@/lib/format";
import { useI18n } from "@/lib/i18n";
import type { QuotaWindow } from "@/types/agentmeter";

interface SegmentedFuelBarProps {
  quota: QuotaWindow;
  tone: "cyan" | "emerald" | "violet";
  segments?: number;
}

export const SegmentedFuelBar: React.FC<SegmentedFuelBarProps> = ({
  quota,
  tone,
  segments = 24,
}) => {
  const { locale, t } = useI18n();
  const remaining = Math.max(0, Math.min(100, quota.remaining_percent));
  const filledCount = Math.round((remaining / 100) * segments);
  const isCritical = remaining <= 18;
  const isWarning = remaining > 18 && remaining <= 38;

  const activeCellStyle = (idx: number) => {
    const ratio = idx / Math.max(1, segments - 1);
    if (isCritical) {
      return {
        background: "linear-gradient(180deg, #ff4d79 0%, #e11d48 100%)",
        boxShadow: "0 0 8px rgba(255, 77, 121, 0.6)",
      };
    }
    if (isWarning) {
      return {
        background: "linear-gradient(180deg, #fcd34d 0%, #f59e0b 100%)",
        boxShadow: "0 0 8px rgba(245, 158, 11, 0.55)",
      };
    }
    if (tone === "emerald") {
      return {
        background:
          ratio > 0.7
            ? "linear-gradient(180deg, #5eead4 0%, #10b981 100%)"
            : "linear-gradient(180deg, #34d399 0%, #059669 100%)",
        boxShadow: "0 0 8px rgba(52, 211, 153, 0.5)",
      };
    }
    if (tone === "violet") {
      return {
        background: "linear-gradient(180deg, #c084fc 0%, #7c3aed 100%)",
        boxShadow: "0 0 8px rgba(192, 132, 252, 0.5)",
      };
    }
    return {
      background:
        ratio > 0.65
          ? "linear-gradient(180deg, #a78bfa 0%, #6366f1 100%)"
          : "linear-gradient(180deg, #22d3ee 0%, #06b6d4 100%)",
      boxShadow:
        ratio > 0.65
          ? "0 0 8px rgba(167, 139, 250, 0.55)"
          : "0 0 8px rgba(34, 211, 238, 0.55)",
    };
  };

  return (
    <div className="space-y-1.5">
      <div className="flex items-center justify-between gap-2 text-[11px]">
        <div className="flex min-w-0 items-center gap-1.5">
          <span className="truncate font-medium tracking-tight text-slate-200">{quota.label}</span>
          {quota.model_group && (
            <span className="hidden truncate rounded bg-white/5 px-1.5 py-0.5 text-[9px] font-mono-hud uppercase tracking-wider text-slate-400 sm:inline">
              {quota.model_group}
            </span>
          )}
        </div>
        <div className="flex shrink-0 items-center gap-2 font-mono-hud">
          <HudTooltip title={quota.label} content={t.tipResetCountdown}>
            <span className="inline-flex items-center gap-1 rounded-md bg-slate-900/90 px-1.5 py-0.5 text-[10px] text-slate-400 border border-slate-800/80">
              <Clock className="h-2.5 w-2.5 text-slate-500" />
              {formatResetCountdown(quota, locale)}
            </span>
          </HudTooltip>
          <span
            className={`text-xs font-bold ${
              isCritical
                ? "text-rose-400"
                : isWarning
                  ? "text-amber-300"
                  : tone === "emerald"
                    ? "text-emerald-300"
                    : "text-cyan-300"
            }`}
          >
            {Math.round(remaining)}%
          </span>
        </div>
      </div>

      <HudTooltip title={`${quota.label} · ${Math.round(remaining)}%`} content={t.tipQuotaBar} className="w-full">
        <div
          className="grid w-full gap-[3px] rounded-lg bg-[#04060b] p-1.5 border border-slate-800/80"
          style={{ gridTemplateColumns: `repeat(${segments}, minmax(0, 1fr))` }}
        >
          {Array.from({ length: segments }).map((_, idx) => {
            const lit = idx < filledCount;
            return (
              <div
                key={idx}
                className="h-2.5 rounded-[2px] transition-all duration-300"
                style={
                  lit
                    ? activeCellStyle(idx)
                    : {
                        background: "rgba(30, 41, 59, 0.55)",
                      }
                }
              />
            );
          })}
        </div>
      </HudTooltip>
    </div>
  );
};
