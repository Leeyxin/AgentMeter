import React from "react";
import { Cpu, Sparkles, TrendingDown, Zap } from "lucide-react";
import { HudTooltip } from "@/components/HudTooltip";
import { SegmentedFuelBar } from "@/components/SegmentedFuelBar";
import {
  formatCost,
  formatDurationMinutes,
  formatTokens,
  providerKey,
} from "@/lib/format";
import { useI18n } from "@/lib/i18n";
import type { ProviderSnapshot } from "@/types/agentmeter";

interface ProviderCardProps {
  provider: ProviderSnapshot;
}

export const ProviderCard: React.FC<ProviderCardProps> = ({ provider }) => {
  const { locale, t } = useI18n();
  const key = providerKey(provider.provider);
  const tone: "cyan" | "emerald" | "violet" =
    key === "codex" ? "emerald" : key === "antigravity" ? "cyan" : "violet";

  const railColor =
    tone === "emerald"
      ? "bg-gradient-to-b from-emerald-400 to-teal-500 shadow-[0_0_12px_rgba(52,211,153,0.7)]"
      : tone === "cyan"
        ? "bg-gradient-to-b from-cyan-400 to-violet-500 shadow-[0_0_12px_rgba(34,211,238,0.7)]"
        : "bg-gradient-to-b from-violet-400 to-indigo-500";

  const badgeCls =
    tone === "emerald"
      ? "border-emerald-400/35 bg-emerald-500/12 text-emerald-300"
      : tone === "cyan"
        ? "border-cyan-400/35 bg-cyan-500/12 text-cyan-300"
        : "border-violet-400/35 bg-violet-500/12 text-violet-300";

  const forecast = provider.burn_forecast;

  return (
    <div className="deck-panel group relative overflow-hidden rounded-2xl p-3.5 pl-4 transition hover:border-slate-700/80">
      <div className={`absolute bottom-3 left-1.5 top-3 w-[3px] rounded-full ${railColor}`} />

      <div className="flex items-start justify-between gap-2">
        <div className="min-w-0">
          <div className="flex items-center gap-2">
            <span
              className={`inline-flex items-center gap-1 rounded-md border px-1.5 py-0.5 text-[10px] font-mono-hud font-bold tracking-widest ${badgeCls}`}
            >
              <Sparkles className="h-2.5 w-2.5" />
              {provider.short_label}
            </span>
            <h3 className="truncate text-[13px] font-semibold tracking-tight text-slate-50">
              {provider.display_name}
            </h3>
          </div>
          <div className="mt-1 flex flex-wrap items-center gap-2 text-[10px] font-mono-hud text-slate-400">
            {provider.plan_tier && <span className="text-slate-300">{provider.plan_tier}</span>}
            {provider.active_session_count > 0 && (
              <span className="inline-flex items-center gap-1 text-emerald-400">
                <span className="h-1.5 w-1.5 rounded-full bg-emerald-400 animate-ping" />
                {t.activeTag(provider.active_session_count)}
              </span>
            )}
            {forecast && forecast.burn_rate_pct_per_hour > 0 && (
              <span
                className={`inline-flex items-center gap-1 ${
                  forecast.status === "overburn"
                    ? "text-rose-400"
                    : forecast.status === "caution"
                      ? "text-amber-300"
                      : "text-cyan-300/85"
                }`}
              >
                <TrendingDown className="h-2.5 w-2.5" />
                {forecast.burn_rate_pct_per_hour.toFixed(1)}
                {t.burnRateUnit}
                {forecast.eta_to_empty_minutes != null &&
                  ` · ${formatDurationMinutes(forecast.eta_to_empty_minutes, locale)}`}
              </span>
            )}
          </div>
        </div>

        <HudTooltip title={`${provider.short_label} · ${t.fluxToday}`} content={t.tipApiEquiv}>
          <div className="text-right font-mono-hud">
            <div className="text-xs font-bold text-slate-100">
              {formatTokens(provider.today_tokens.total_tokens)}
            </div>
            <div className="text-[10px] text-slate-400">
              {formatCost(provider.today_tokens.estimated_cost_usd)} {t.eqSuffix}
            </div>
          </div>
        </HudTooltip>
      </div>

      {provider.quotas.length > 0 ? (
        <div className="mt-3 space-y-2.5">
          {provider.quotas.map((q) => (
            <SegmentedFuelBar key={q.id} quota={q} tone={tone} />
          ))}
        </div>
      ) : (
        <div className="mt-3 rounded-xl border border-dashed border-slate-800 bg-[#04060b]/80 px-3 py-2 text-[11px] text-slate-400">
          {provider.health.message}
        </div>
      )}

      <div className="mt-3 flex items-center justify-between border-t border-white/5 pt-2 text-[10px] font-mono-hud text-slate-400">
        <HudTooltip title={t.cacheHit} content={t.tipProviderCache}>
          <span className="inline-flex items-center gap-1">
            <Zap className="h-3 w-3 text-cyan-400" />
            {t.cacheLabel}{" "}
            <strong className="text-slate-200">
              {provider.today_tokens.cache_hit_rate_percent.toFixed(1)}%
            </strong>
          </span>
        </HudTooltip>
        <HudTooltip title={provider.health.source_kind} content={t.tipProviderLogs}>
          <span className="inline-flex items-center gap-1">
            <Cpu className="h-3 w-3 text-violet-400" />
            {provider.health.indexed_sessions} {t.logsLabel} · {provider.health.latency_ms ?? 0}ms
          </span>
        </HudTooltip>
      </div>
    </div>
  );
};
