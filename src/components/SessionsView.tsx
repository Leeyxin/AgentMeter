import React from "react";
import { FolderGit2, Layers, Wrench, Zap } from "lucide-react";
import { FluxChart } from "@/components/FluxChart";
import { HudTooltip } from "@/components/HudTooltip";
import {
  formatCost,
  formatRelativeTime,
  formatTokens,
  providerAccent,
  providerKey,
} from "@/lib/format";
import { useI18n } from "@/lib/i18n";
import type {
  DailyUsagePoint,
  ProjectAttribution,
  SessionSummary,
} from "@/types/agentmeter";

interface SessionsViewProps {
  sessions: SessionSummary[];
  dailyTrend: DailyUsagePoint[];
  projects: ProjectAttribution[];
}

export const SessionsView: React.FC<SessionsViewProps> = ({
  sessions,
  dailyTrend,
  projects,
}) => {
  const { locale, t } = useI18n();

  return (
    <div className="space-y-3.5">
      <FluxChart dailyTrend={dailyTrend} projects={projects} />

      <div className="space-y-2.5">
        <div className="flex items-center justify-between px-1 font-mono-hud text-[10px] uppercase tracking-[0.14em] text-slate-500">
          <span>{t.recentStreams}</span>
          <span>{t.sessionCount(sessions.length)}</span>
        </div>

        {sessions.length === 0 ? (
          <div className="deck-panel rounded-2xl p-6 text-center font-mono-hud text-xs text-slate-400">
            {t.noSessions}
          </div>
        ) : (
          sessions.map((s) => {
            const accent = providerAccent(s.provider);
            const key = providerKey(s.provider).toUpperCase().slice(0, 3);
            const cachePct = Math.min(100, Math.max(0, s.tokens.cache_hit_rate_percent));
            return (
              <div
                key={`${providerKey(s.provider)}-${s.id}`}
                className="deck-panel rounded-2xl p-3 transition hover:border-slate-700/80"
              >
                <div className="flex items-start justify-between gap-2">
                  <div className="flex min-w-0 items-center gap-2">
                    <span
                      className={`shrink-0 rounded-md border px-1.5 py-0.5 font-mono-hud text-[10px] font-bold ${accent.badge}`}
                    >
                      {key}
                    </span>
                    <span className="flex min-w-0 items-center gap-1 truncate text-xs font-semibold text-slate-50">
                      <FolderGit2 className="h-3.5 w-3.5 shrink-0 text-slate-400" />
                      <span className="truncate">{s.project_name}</span>
                    </span>
                    {s.is_active && (
                      <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-emerald-400 shadow-[0_0_8px_#34d399] animate-pulse" />
                    )}
                  </div>
                  <span className="shrink-0 font-mono-hud text-[10px] text-slate-400">
                    {formatRelativeTime(s.updated_at, locale)}
                  </span>
                </div>

                <div className="mt-2.5 flex flex-wrap items-center justify-between gap-2 font-mono-hud text-[10px] text-slate-400">
                  <div className="flex items-center gap-2">
                    {s.model && (
                      <span className="rounded border border-white/10 bg-white/5 px-1.5 py-0.5 text-slate-200">
                        {s.model}
                      </span>
                    )}
                    <HudTooltip title={`${s.turn_count}${t.turnsUnit} · ${s.tool_call_count}${t.opsUnit}`} content={t.tipSessionTurns}>
                      <span className="inline-flex items-center gap-2">
                        <span className="inline-flex items-center gap-1">
                          <Layers className="h-3 w-3 text-slate-500" />
                          {s.turn_count}
                          {t.turnsUnit}
                        </span>
                        <span className="inline-flex items-center gap-1">
                          <Wrench className="h-3 w-3 text-slate-500" />
                          {s.tool_call_count}
                          {t.opsUnit}
                        </span>
                      </span>
                    </HudTooltip>
                  </div>

                  <div className="flex items-center gap-2 text-slate-100">
                    <span className="font-bold">{formatTokens(s.tokens.total_tokens)}</span>
                    <HudTooltip title={t.cacheHit} content={t.tipSessionCache}>
                      <span className="inline-flex items-center gap-0.5 text-cyan-300">
                        <Zap className="h-3 w-3" />
                        {cachePct.toFixed(0)}%
                      </span>
                    </HudTooltip>
                    <span className="text-emerald-300">
                      {formatCost(s.tokens.estimated_cost_usd)}
                    </span>
                  </div>
                </div>

                <div className="mt-2 h-1 w-full overflow-hidden rounded-full bg-slate-900">
                  <div
                    className={`h-full rounded-full bg-gradient-to-r ${accent.bar}`}
                    style={{ width: `${cachePct}%` }}
                  />
                </div>
              </div>
            );
          })
        )}
      </div>
    </div>
  );
};
