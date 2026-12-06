import React, { useMemo, useState } from "react";
import { Cpu, Flame, Radio, TrendingDown, Zap } from "lucide-react";
import { HudTooltip } from "@/components/HudTooltip";
import {
  formatCost,
  formatDurationMinutes,
  formatTokens,
  providerKey,
} from "@/lib/format";
import { useI18n } from "@/lib/i18n";
import { useHudTheme } from "@/lib/theme";
import type { BurnForecast, DashboardSnapshot, ProviderSnapshot } from "@/types/agentmeter";

interface HorizonDeckProps {
  snapshot: DashboardSnapshot;
  providers: ProviderSnapshot[];
}

export const HorizonDeck: React.FC<HorizonDeckProps> = ({ snapshot, providers }) => {
  const { locale, t } = useI18n();
  const { palette } = useHudTheme();
  const [selectedKey, setSelectedKey] = useState<string>("auto");

  const focusedProvider = useMemo(() => {
    if (providers.length === 0) return null;
    if (selectedKey !== "auto") {
      const exact = providers.find((p) => providerKey(p.provider) === selectedKey);
      if (exact) return exact;
    }
    return (
      providers.find((p) => p.primary_remaining_percent != null) ??
      providers[0] ??
      null
    );
  }, [providers, selectedKey]);

  const activeKey = focusedProvider ? providerKey(focusedProvider.provider) : "antigravity";
  const isCodex = activeKey === "codex";
  const primaryPercent = focusedProvider?.primary_remaining_percent ?? 0;
  const hasPercent = focusedProvider?.primary_remaining_percent != null;
  const clamped = Math.max(0, Math.min(100, primaryPercent));

  const cx = 150;
  const cy = 122;
  const radius = 94;
  const arcLength = Math.PI * radius;
  const dashOffset = arcLength * (1 - clamped / 100);

  const theta = Math.PI * (1 - clamped / 100);
  const tipX = cx + radius * Math.cos(theta);
  const tipY = cy - radius * Math.sin(theta);

  const primaryColor =
    clamped <= 18
      ? "#ff4d79"
      : clamped <= 35
        ? "#fbbf24"
        : isCodex
          ? palette.codexPrimary
          : palette.primary;
  const secondaryColor = isCodex ? palette.codexSecondary : palette.secondary;

  const totalActiveSessions = providers.reduce((sum, p) => sum + p.active_session_count, 0);
  const cacheHit = snapshot.total_today_tokens.cache_hit_rate_percent;
  const forecast: BurnForecast | null | undefined = focusedProvider?.burn_forecast;

  const burnBadge = (() => {
    if (!forecast || forecast.status === "idle") {
      return {
        text: t.burnIdle,
        cls: "border-white/10 bg-white/5 text-slate-400",
      };
    }
    if (forecast.status === "overburn") {
      return {
        text: t.burnOverburn,
        cls: "border-rose-400/45 bg-rose-500/15 text-rose-200",
      };
    }
    if (forecast.status === "caution") {
      return {
        text: t.burnCaution,
        cls: "border-amber-400/45 bg-amber-500/15 text-amber-200",
      };
    }
    return {
      text: t.burnSafe,
      cls: "border-emerald-400/40 bg-emerald-500/12 text-emerald-200",
    };
  })();

  return (
    <section className="deck-panel deck-panel-glow-accent overflow-hidden rounded-3xl p-4">
      <div className="pointer-events-none absolute inset-x-0 top-0 h-[1px] overflow-hidden">
        <div
          className="animate-scan-beam h-full w-1/3"
          style={{
            background: `linear-gradient(90deg, transparent, ${primaryColor}, transparent)`,
          }}
        />
      </div>

      <div className="pointer-events-none absolute left-2.5 top-2.5 h-2.5 w-2.5 border-l border-t border-white/25" />
      <div className="pointer-events-none absolute right-2.5 top-2.5 h-2.5 w-2.5 border-r border-t border-white/25" />
      <div className="pointer-events-none absolute bottom-2.5 left-2.5 h-2.5 w-2.5 border-b border-l border-white/20" />
      <div className="pointer-events-none absolute bottom-2.5 right-2.5 h-2.5 w-2.5 border-b border-r border-white/20" />

      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-1.5">
          {providers.map((p) => {
            const key = providerKey(p.provider);
            const active = focusedProvider && providerKey(focusedProvider.provider) === key;
            const accent = key === "codex" ? palette.codexPrimary : palette.primary;
            return (
              <button
                key={key}
                type="button"
                onClick={() => setSelectedKey(key)}
                style={
                  active
                    ? {
                        borderColor: `${accent}99`,
                        backgroundColor: `${accent}22`,
                        boxShadow: `0 0 16px ${accent}44`,
                      }
                    : undefined
                }
                className={`group flex items-center gap-1.5 rounded-xl border px-2.5 py-1 text-[11px] font-mono-hud font-semibold transition ${
                  active
                    ? "text-white"
                    : "border-slate-800 bg-slate-950/70 text-slate-400 hover:border-slate-700 hover:text-slate-200"
                }`}
              >
                <span
                  className={`h-1.5 w-1.5 rounded-full ${
                    p.active_session_count > 0 ? "animate-pulse" : ""
                  }`}
                  style={{
                    backgroundColor: p.active_session_count > 0 ? accent : "#475569",
                  }}
                />
                <span>{p.short_label}</span>
                {p.primary_remaining_percent != null && (
                  <span className="text-[10px] opacity-80">
                    {Math.round(p.primary_remaining_percent)}%
                  </span>
                )}
              </button>
            );
          })}
        </div>

        <HudTooltip title={totalActiveSessions > 0 ? t.liveCount(totalActiveSessions) : t.standby} content={t.tipLiveBadge}>
          <div className="inline-flex items-center gap-1 rounded-full border border-slate-800 bg-slate-950/80 px-2 py-0.5 text-[10px] font-mono-hud text-slate-300">
            <Radio
              className={`h-3 w-3 ${
                totalActiveSessions > 0 ? "text-emerald-400 animate-pulse" : "text-slate-500"
              }`}
            />
            {totalActiveSessions > 0 ? t.liveCount(totalActiveSessions) : t.standby}
          </div>
        </HudTooltip>
      </div>

      {/* 180-Degree Aerospace Horizon Gauge */}
      <div className="relative mt-1 flex flex-col items-center">
        <svg viewBox="0 0 300 144" className="w-full max-w-[290px] overflow-visible">
          <defs>
            <linearGradient id="horizonGrad" x1="0%" y1="0%" x2="100%" y2="0%">
              <stop offset="0%" stopColor={primaryColor} />
              <stop offset="100%" stopColor={secondaryColor} />
            </linearGradient>
            <filter id="neonGlow" x="-30%" y="-30%" width="160%" height="160%">
              <feGaussianBlur stdDeviation="4" result="blur" />
              <feMerge>
                <feMergeNode in="blur" />
                <feMergeNode in="SourceGraphic" />
              </feMerge>
            </filter>
          </defs>

          {Array.from({ length: 25 }).map((_, i) => {
            const angle = Math.PI * (1 - i / 24);
            const major = i % 6 === 0;
            const r1 = radius + (major ? 14 : 10);
            const r2 = radius + 6;
            const x1 = cx + r1 * Math.cos(angle);
            const y1 = cy - r1 * Math.sin(angle);
            const x2 = cx + r2 * Math.cos(angle);
            const y2 = cy - r2 * Math.sin(angle);
            return (
              <line
                key={i}
                x1={x1}
                y1={y1}
                x2={x2}
                y2={y2}
                stroke={major ? "rgba(226, 232, 240, 0.35)" : "rgba(148, 163, 184, 0.16)"}
                strokeWidth={major ? 1.5 : 1}
                strokeLinecap="round"
              />
            );
          })}

          <path
            d={`M ${cx - radius} ${cy} A ${radius} ${radius} 0 0 1 ${cx + radius} ${cy}`}
            fill="none"
            stroke="rgba(30, 41, 59, 0.7)"
            strokeWidth="10"
            strokeLinecap="round"
          />

          {hasPercent && (
            <path
              d={`M ${cx - radius} ${cy} A ${radius} ${radius} 0 0 1 ${cx + radius} ${cy}`}
              fill="none"
              stroke="url(#horizonGrad)"
              strokeWidth="10"
              strokeLinecap="round"
              strokeDasharray={arcLength}
              strokeDashoffset={dashOffset}
              filter="url(#neonGlow)"
              className="transition-all duration-700 ease-out"
            />
          )}

          {hasPercent && (
            <g filter="url(#neonGlow)">
              <circle cx={tipX} cy={tipY} r="5.5" fill="#ffffff" />
              <circle cx={tipX} cy={tipY} r="9" fill={primaryColor} fillOpacity="0.35" />
            </g>
          )}

          <polyline
            points="66,122 104,122 114,114 122,130 132,102 142,134 152,116 160,122 234,122"
            fill="none"
            stroke={primaryColor}
            strokeOpacity="0.34"
            strokeWidth="1.6"
            strokeLinecap="round"
            strokeLinejoin="round"
            className="animate-pulse-wave"
          />
        </svg>

        <HudTooltip
          title={focusedProvider?.display_name ?? "AGENT METER"}
          content={t.tipHorizonGauge}
          className="-mt-[78px]"
        >
          <div className="flex flex-col items-center text-center">
            <span className="text-[10px] font-mono-hud uppercase tracking-[0.18em] text-slate-400">
              {focusedProvider?.display_name ?? "AGENT METER"}
            </span>
            <div className="mt-0.5 flex items-baseline gap-1 font-mono-hud">
              <span className="text-4xl font-bold tracking-tighter text-white">
                {hasPercent ? Math.round(clamped) : "--"}
              </span>
              <span className="text-sm font-semibold text-slate-400">%</span>
            </div>
            <span className="mt-0.5 rounded-full border border-white/10 bg-white/5 px-2.5 py-0.5 text-[10px] font-mono-hud text-slate-300">
              {focusedProvider?.quotas[0]?.label ?? focusedProvider?.plan_tier ?? t.ready}
            </span>
          </div>
        </HudTooltip>
      </div>

      {/* Burn Rate & ETA Forecast Telemetry Strip */}
      <HudTooltip title={burnBadge.text} content={t.tipBurnForecast} className="mt-3 w-full">
        <div className="flex w-full flex-wrap items-center justify-between gap-2 rounded-2xl border border-white/[0.06] bg-[#04060d]/90 px-3 py-2 font-mono-hud text-[10px]">
          <span className={`inline-flex items-center gap-1 rounded-full border px-2 py-0.5 font-semibold ${burnBadge.cls}`}>
            <TrendingDown className="h-3 w-3" />
            {burnBadge.text}
          </span>

          <div className="flex items-center gap-2 text-slate-300">
            {forecast && forecast.burn_rate_pct_per_hour > 0 ? (
              <>
                <span>
                  {forecast.burn_rate_pct_per_hour.toFixed(1)}
                  {t.burnRateUnit}
                </span>
                {forecast.eta_to_empty_minutes != null && (
                  <span className="text-slate-400">
                    · {t.etaEmpty(formatDurationMinutes(forecast.eta_to_empty_minutes, locale))}
                  </span>
                )}
              </>
            ) : (
              <span className="text-slate-500">0.0{t.burnRateUnit}</span>
            )}
          </div>
        </div>
      </HudTooltip>

      {/* Cyber Bento Telemetry Strip */}
      <div className="mt-3 grid grid-cols-3 gap-2">
        <HudTooltip title={t.fluxToday} content={t.tipFluxToday} className="w-full">
          <div className="w-full rounded-2xl border border-slate-800/90 bg-[#050811]/90 p-2.5 transition hover:border-slate-700">
            <div className="flex items-center gap-1 text-[9px] font-mono-hud uppercase tracking-wider text-slate-400">
              <Flame className="h-3 w-3 text-amber-400" />
              {t.fluxToday}
            </div>
            <div className="mt-1 font-mono-hud text-sm font-bold text-slate-50">
              {formatTokens(snapshot.total_today_tokens.total_tokens)}
            </div>
          </div>
        </HudTooltip>

        <HudTooltip title={t.cacheHit} content={t.tipCacheHit} className="w-full">
          <div className="w-full rounded-2xl border border-slate-800/90 bg-[#050811]/90 p-2.5 transition hover:border-slate-700">
            <div className="flex items-center gap-1 text-[9px] font-mono-hud uppercase tracking-wider text-slate-400">
              <Zap className="h-3 w-3" style={{ color: palette.primary }} />
              {t.cacheHit}
            </div>
            <div className="mt-1 font-mono-hud text-sm font-bold" style={{ color: palette.primary }}>
              {cacheHit.toFixed(1)}%
            </div>
            <div className="mt-1 h-1 w-full overflow-hidden rounded-full bg-slate-800">
              <div
                className="h-full rounded-full"
                style={{
                  width: `${Math.min(100, cacheHit)}%`,
                  background: `linear-gradient(90deg, ${palette.primary}, ${palette.secondary})`,
                }}
              />
            </div>
          </div>
        </HudTooltip>

        <HudTooltip title={t.apiEquiv} content={t.tipApiEquiv} className="w-full">
          <div className="w-full rounded-2xl border border-slate-800/90 bg-[#050811]/90 p-2.5 transition hover:border-slate-700">
            <div className="flex items-center gap-1 text-[9px] font-mono-hud uppercase tracking-wider text-slate-400">
              <Cpu className="h-3 w-3 text-emerald-400" />
              {t.apiEquiv}
            </div>
            <div className="mt-1 font-mono-hud text-sm font-bold text-emerald-300">
              {formatCost(snapshot.total_today_tokens.estimated_cost_usd)}
            </div>
          </div>
        </HudTooltip>
      </div>
    </section>
  );
};
