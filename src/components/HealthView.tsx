import React from "react";
import {
  Activity,
  AlertTriangle,
  Bell,
  CheckCircle2,
  ShieldCheck,
  Sparkles,
  Trash2,
  XCircle,
} from "lucide-react";
import { formatRelativeTime, providerKey } from "@/lib/format";
import { useI18n, type Messages } from "@/lib/i18n";
import type { AlertEvent, HealthStatus, ProviderSnapshot } from "@/types/agentmeter";

interface HealthViewProps {
  providers: ProviderSnapshot[];
  alerts: AlertEvent[];
  isDemoMode: boolean;
  onTestAlert: () => Promise<void>;
  onClearAlerts: () => Promise<void>;
}

function statusBadge(status: HealthStatus, t: Messages) {
  switch (status) {
    case "healthy":
      return {
        icon: CheckCircle2,
        text: t.statusOnline,
        cls: "bg-emerald-500/15 text-emerald-300 border-emerald-400/35",
      };
    case "degraded":
      return {
        icon: AlertTriangle,
        text: t.statusPartial,
        cls: "bg-amber-500/15 text-amber-300 border-amber-400/35",
      };
    case "disabled":
      return {
        icon: XCircle,
        text: t.statusMuted,
        cls: "bg-slate-800/80 text-slate-400 border-slate-700",
      };
    default:
      return {
        icon: XCircle,
        text: status === "not_installed" ? t.statusUnlinked : t.statusOffline,
        cls: "bg-rose-500/15 text-rose-300 border-rose-400/35",
      };
  }
}

export const HealthView: React.FC<HealthViewProps> = ({
  providers,
  alerts,
  isDemoMode,
  onTestAlert,
  onClearAlerts,
}) => {
  const { locale, t } = useI18n();

  return (
    <div className="space-y-3">
      {/* Cross-Device Smart Alerts Feed */}
      <div className="deck-panel rounded-2xl p-3.5">
        <div className="flex items-center justify-between gap-2">
          <div className="flex items-center gap-1.5 font-mono-hud text-[10px] font-bold uppercase tracking-[0.14em] text-slate-200">
            <Bell className="h-3.5 w-3.5 text-amber-400" />
            <span>{t.alertsTitle}</span>
          </div>
          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={onTestAlert}
              className="rounded-lg border border-cyan-400/35 bg-cyan-500/12 px-2 py-0.5 font-mono-hud text-[10px] text-cyan-200 hover:bg-cyan-500/20"
            >
              {t.testAlertBtn}
            </button>
            {alerts.length > 0 && (
              <button
                type="button"
                onClick={onClearAlerts}
                className="inline-flex items-center gap-1 rounded-lg border border-white/10 bg-white/5 px-2 py-0.5 font-mono-hud text-[10px] text-slate-400 hover:text-rose-300"
              >
                <Trash2 className="h-2.5 w-2.5" />
                {t.clearAlertsBtn}
              </button>
            )}
          </div>
        </div>

        {alerts.length === 0 ? (
          <p className="mt-2 text-[11px] text-slate-400">{t.noAlerts}</p>
        ) : (
          <div className="mt-2.5 space-y-2">
            {alerts.slice(0, 6).map((a) => {
              const badgeColor =
                a.kind === "low_quota"
                  ? "border-rose-400/35 bg-rose-500/10 text-rose-200"
                  : a.kind === "quota_refilled"
                    ? "border-emerald-400/35 bg-emerald-500/10 text-emerald-200"
                    : "border-cyan-400/35 bg-cyan-500/10 text-cyan-200";
              return (
                <div
                  key={a.id}
                  className={`rounded-xl border px-2.5 py-2 text-[11px] ${badgeColor}`}
                >
                  <div className="flex items-center justify-between gap-2">
                    <span className="inline-flex items-center gap-1 font-semibold">
                      <Sparkles className="h-3 w-3" />
                      {a.title}
                    </span>
                    <span className="font-mono-hud text-[9px] opacity-75">
                      {formatRelativeTime(a.created_at, locale)}
                    </span>
                  </div>
                  <p className="mt-0.5 opacity-85">{a.message}</p>
                </div>
              );
            })}
          </div>
        )}
      </div>

      {/* Privacy Shield */}
      <div className="deck-panel deck-panel-glow-cyan flex items-start gap-2.5 rounded-2xl p-3 text-[11px] text-cyan-100/90">
        <ShieldCheck className="mt-0.5 h-4 w-4 shrink-0 text-cyan-300" />
        <div>
          <p className="font-mono-hud text-[11px] font-bold tracking-wider text-cyan-200">
            {t.privacyTitle}
          </p>
          <p className="mt-0.5 text-slate-300">{t.privacyDesc}</p>
        </div>
      </div>

      {isDemoMode && (
        <div className="rounded-2xl border border-amber-400/35 bg-amber-500/10 px-3 py-2 font-mono-hud text-[10px] text-amber-200">
          {t.simNotice}
        </div>
      )}

      {/* Provider Data Health Cards (active providers only unless enabled) */}
      <div className="space-y-2.5">
        {providers
          .filter(
            (p) =>
              p.enabled ||
              providerKey(p.provider) === "antigravity" ||
              providerKey(p.provider) === "codex",
          )
          .map((p) => {
            const badge = statusBadge(p.health.status, t);
            const Icon = badge.icon;
            return (
              <div key={providerKey(p.provider)} className="deck-panel rounded-2xl p-3">
                <div className="flex items-center justify-between gap-2">
                  <div className="text-xs font-semibold text-slate-50">{p.display_name}</div>
                  <span
                    className={`inline-flex items-center gap-1 rounded-full border px-2 py-0.5 font-mono-hud text-[9px] font-bold tracking-wider ${badge.cls}`}
                  >
                    <Icon className="h-3 w-3" />
                    {badge.text}
                  </span>
                </div>

                <p className="mt-1.5 text-[11px] text-slate-300">{p.health.message}</p>

                <div className="mt-2 flex flex-wrap items-center gap-x-3 gap-y-1 font-mono-hud text-[10px] text-slate-400">
                  <span className="inline-flex items-center gap-1 text-cyan-300/80">
                    <Activity className="h-3 w-3" />
                    {p.health.source_kind}
                  </span>
                  {p.health.source_location && (
                    <span className="truncate text-slate-300">{p.health.source_location}</span>
                  )}
                  {p.health.latency_ms != null && <span>{p.health.latency_ms}ms</span>}
                  {p.health.last_synced_at && (
                    <span>{formatRelativeTime(p.health.last_synced_at, locale)}</span>
                  )}
                </div>
              </div>
            );
          })}
      </div>
    </div>
  );
};
