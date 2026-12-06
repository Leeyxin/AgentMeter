import React, { useState } from "react";
import { BarChart3, FolderKanban, Zap } from "lucide-react";
import { HudTooltip } from "@/components/HudTooltip";
import { formatCost, formatTokens, providerKey } from "@/lib/format";
import { useI18n } from "@/lib/i18n";
import { useHudTheme } from "@/lib/theme";
import type { DailyUsagePoint, ProjectAttribution } from "@/types/agentmeter";

interface FluxChartProps {
  dailyTrend: DailyUsagePoint[];
  projects: ProjectAttribution[];
}

export const FluxChart: React.FC<FluxChartProps> = ({ dailyTrend, projects }) => {
  const { t } = useI18n();
  const { palette } = useHudTheme();
  const [hoveredIdx, setHoveredIdx] = useState<number | null>(null);

  const maxTokens = Math.max(1, ...dailyTrend.map((d) => d.total_tokens));
  const total7dTokens = dailyTrend.reduce((sum, d) => sum + d.total_tokens, 0);
  const total7dCost = dailyTrend.reduce((sum, d) => sum + d.estimated_cost_usd, 0);
  const activePoint =
    hoveredIdx != null ? dailyTrend[hoveredIdx] : dailyTrend[dailyTrend.length - 1];

  const maxProjectTokens = Math.max(1, ...projects.map((p) => p.total_tokens));

  return (
    <div className="space-y-3">
      {/* 7-Day Flux Waveform */}
      <div className="deck-panel rounded-2xl p-3.5">
        <div className="flex items-center justify-between gap-2">
          <HudTooltip title={t.trendTitle} content={t.tipTrendChart}>
            <div className="flex items-center gap-1.5 font-mono-hud text-[10px] font-bold uppercase tracking-[0.14em] text-slate-300">
              <BarChart3 className="h-3.5 w-3.5" style={{ color: palette.primary }} />
              <span>{t.trendTitle}</span>
            </div>
          </HudTooltip>
          <div className="font-mono-hud text-[10px] text-slate-400">
            {t.trendTotal}:{" "}
            <strong className="text-slate-100">{formatTokens(total7dTokens)}</strong> ·{" "}
            <span className="text-emerald-300">{formatCost(total7dCost)}</span>
          </div>
        </div>

        {/* Interactive 7-day plasma columns */}
        <div className="mt-3 grid h-24 grid-cols-7 items-end gap-1.5 rounded-xl border border-white/5 bg-[#04060b]/90 px-2.5 pb-2 pt-3">
          {dailyTrend.map((pt, idx) => {
            const heightPct = pt.total_tokens > 0 ? Math.max(10, (pt.total_tokens / maxTokens) * 100) : 4;
            const isSelected = hoveredIdx === idx || (hoveredIdx == null && idx === dailyTrend.length - 1);
            return (
              <button
                key={pt.date}
                type="button"
                onMouseEnter={() => setHoveredIdx(idx)}
                onMouseLeave={() => setHoveredIdx(null)}
                onClick={() => setHoveredIdx(idx)}
                className="group flex h-full flex-col items-center justify-end gap-1.5 focus:outline-none"
              >
                <div className="flex w-full flex-1 items-end">
                  <div
                    className="w-full rounded-t-md transition-all duration-300"
                    style={{
                      height: `${heightPct}%`,
                      background:
                        pt.total_tokens > 0
                          ? `linear-gradient(180deg, ${palette.primary} 0%, ${palette.secondary} 100%)`
                          : "rgba(51, 65, 85, 0.35)",
                      opacity: isSelected ? 1 : 0.55,
                      boxShadow: isSelected && pt.total_tokens > 0 ? `0 0 12px ${palette.primary}66` : "none",
                    }}
                  />
                </div>
                <span
                  className={`font-mono-hud text-[9px] ${
                    isSelected ? "font-bold text-white" : "text-slate-500"
                  }`}
                >
                  {pt.label}
                </span>
              </button>
            );
          })}
        </div>

        {activePoint && (
          <div className="mt-2 flex items-center justify-between font-mono-hud text-[10px] text-slate-400">
            <span>{activePoint.date}</span>
            <span className="text-slate-200">
              {formatTokens(activePoint.total_tokens)} tok · {formatCost(activePoint.estimated_cost_usd)} ·{" "}
              {activePoint.session_count} {t.turnsUnit === "轮" ? "会话" : "sess"}
            </span>
          </div>
        )}
      </div>

      {/* Project Attribution Leaderboard */}
      <div className="deck-panel rounded-2xl p-3.5">
        <div className="flex items-center justify-between gap-2">
          <HudTooltip title={t.projectsTitle} content={t.tipProjectBoard}>
            <div className="flex items-center gap-1.5 font-mono-hud text-[10px] font-bold uppercase tracking-[0.14em] text-slate-300">
              <FolderKanban className="h-3.5 w-3.5" style={{ color: palette.secondary }} />
              <span>{t.projectsTitle}</span>
            </div>
          </HudTooltip>
          <span className="font-mono-hud text-[10px] text-slate-500">{projects.length}</span>
        </div>

        {projects.length === 0 ? (
          <p className="mt-2 text-[11px] text-slate-500">{t.noProjects}</p>
        ) : (
          <div className="mt-2.5 space-y-2.5">
            {projects.map((proj, idx) => {
              const widthPct = Math.max(8, (proj.total_tokens / maxProjectTokens) * 100);
              return (
                <div key={proj.project_name} className="space-y-1">
                  <div className="flex items-center justify-between gap-2 text-[11px]">
                    <div className="flex min-w-0 items-center gap-1.5">
                      <span className="font-mono-hud text-[10px] text-slate-500">
                        #{idx + 1}
                      </span>
                      <span className="truncate font-semibold text-slate-100">
                        {proj.project_name}
                      </span>
                      <div className="flex gap-1">
                        {proj.providers.map((pr) => (
                          <span
                            key={providerKey(pr)}
                            className="rounded bg-white/5 px-1 py-0.5 font-mono-hud text-[8px] uppercase text-slate-400"
                          >
                            {providerKey(pr).slice(0, 3)}
                          </span>
                        ))}
                      </div>
                    </div>
                    <div className="flex shrink-0 items-center gap-2 font-mono-hud text-[10px]">
                      <span className="inline-flex items-center gap-0.5 text-cyan-300">
                        <Zap className="h-2.5 w-2.5" />
                        {proj.cache_hit_rate_percent.toFixed(0)}%
                      </span>
                      <span className="font-bold text-slate-100">
                        {formatTokens(proj.total_tokens)}
                      </span>
                      <span className="text-emerald-300">{formatCost(proj.estimated_cost_usd)}</span>
                    </div>
                  </div>
                  <div className="h-1.5 w-full overflow-hidden rounded-full bg-slate-900">
                    <div
                      className="h-full rounded-full transition-all duration-500"
                      style={{
                        width: `${widthPct}%`,
                        background: `linear-gradient(90deg, ${palette.primary}, ${palette.secondary})`,
                      }}
                    />
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </div>
    </div>
  );
};
