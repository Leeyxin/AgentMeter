import React, { useState } from "react";
import {
  Activity,
  Gauge,
  HeartPulse,
  History,
  Languages,
  Minus,
  Palette,
  PanelTop,
  Pin,
  PinOff,
  RefreshCw,
  Share2,
} from "lucide-react";
import { api } from "@/lib/api";
import { HealthView } from "@/components/HealthView";
import { HorizonDeck } from "@/components/HorizonDeck";
import { ProviderCard } from "@/components/ProviderCard";
import { SessionsView } from "@/components/SessionsView";
import { SyncPairingPanel } from "@/components/SyncPairingPanel";
import { useAgentMeter } from "@/hooks/useAgentMeter";
import { isProviderAvailable, providerKey } from "@/lib/format";
import { useI18n } from "@/lib/i18n";
import { useHudTheme } from "@/lib/theme";
import type { ActiveTab } from "@/types/agentmeter";

export default function App() {
  const { locale, t, toggleLocale } = useI18n();
  const { palette, cycleTheme } = useHudTheme();
  const {
    runtime,
    snapshot,
    settings,
    pairingInfo,
    pairedNodes,
    fleet,
    selectedNodeId,
    pinned,
    miniHudOpen,
    isRefreshing,
    error,
    refreshNow,
    refreshFleet,
    selectNode,
    saveSettings,
    rotateToken,
    pairNode,
    removeNode,
    togglePin,
    toggleMiniHud,
    sendTestAlert,
    clearAlerts,
  } = useAgentMeter();

  const initialTab = (() => {
    const param = new URLSearchParams(window.location.search).get("tab");
    if (param === "pulse" || param === "sessions" || param === "health" || param === "sync") {
      return param;
    }
    return "pulse";
  })();
  const [activeTab, setActiveTab] = useState<ActiveTab>(initialTab);
  const isMobile = runtime?.is_mobile ?? false;
  const visibleProviders = (snapshot?.providers ?? []).filter(isProviderAvailable);
  const alertCount = snapshot?.alerts?.length ?? 0;

  const tabs: Array<{
    id: ActiveTab;
    label: string;
    icon: React.ComponentType<{ className?: string }>;
    badge?: number;
  }> = [
    { id: "pulse", label: t.tabDeck, icon: Gauge },
    { id: "sessions", label: t.tabFlux, icon: History },
    { id: "health", label: t.tabDiag, icon: HeartPulse, badge: alertCount > 0 ? alertCount : undefined },
    { id: "sync", label: t.tabLink, icon: Share2 },
  ];

  const handleSurfaceMouseDown = (e: React.MouseEvent<HTMLDivElement>) => {
    if (isMobile || e.button !== 0) return;
    const target = e.target as HTMLElement | null;
    if (
      target?.closest(
        "button, a, input, textarea, select, label, [role='button'], [data-no-drag]",
      )
    ) {
      return;
    }
    void api.startWindowDragging();
  };

  return (
    <div
      onMouseDown={handleSurfaceMouseDown}
      className="cockpit-bg relative flex h-full flex-col select-none text-slate-100"
    >
      {/* Compact Machined Cockpit Top Bezel */}
      <header
        data-tauri-drag-region={!isMobile ? true : undefined}
        className="safe-top relative flex shrink-0 items-center justify-between border-b border-white/[0.07] bg-[#060911]/88 px-4 pb-3.5 backdrop-blur-xl"
      >
        {/* Subtle centered desktop drag pill */}
        {!isMobile && (
          <div
            data-tauri-drag-region
            className="pointer-events-none absolute inset-x-0 top-1.5 flex justify-center"
          >
            <span className="h-[3px] w-9 rounded-full bg-white/15" />
          </div>
        )}
        <div className="flex min-w-0 items-center gap-2.5">
          <div
            className="relative flex h-7 w-7 shrink-0 items-center justify-center rounded-xl border bg-slate-950"
            style={{
              borderColor: `${palette.primary}66`,
              boxShadow: `0 0 18px ${palette.primary}38`,
            }}
          >
            <Activity className="h-3.5 w-3.5" style={{ color: palette.primary }} />
            <span className="absolute -right-0.5 -top-0.5 h-2 w-2 rounded-full bg-emerald-400 shadow-[0_0_8px_#34d399]" />
          </div>
          <div className="min-w-0">
            <div className="flex items-center gap-1.5">
              <h1 className="font-mono-hud text-xs font-bold tracking-[0.18em] text-white">
                AGENTMETER
              </h1>
              {snapshot?.is_demo_mode && (
                <span className="rounded border border-amber-400/40 bg-amber-500/15 px-1.5 py-0.5 font-mono-hud text-[9px] font-bold uppercase text-amber-300">
                  {t.simBadge}
                </span>
              )}
            </div>
            <p className="truncate font-mono-hud text-[10px] text-slate-400">
              {(snapshot?.node.hostname ?? runtime?.hostname ?? "LOCAL").replace(/\.local$/, "")} ·{" "}
              {(snapshot?.node.platform ?? runtime?.platform ?? "OS").toUpperCase()}
            </p>
          </div>
        </div>

        <div className="flex shrink-0 items-center gap-1">
          <button
            type="button"
            onClick={cycleTheme}
            title={t.themeTitle}
            className="rounded-xl border border-white/10 bg-white/5 p-1.5 text-slate-300 transition hover:border-white/25 hover:text-white"
          >
            <Palette className="h-3.5 w-3.5" style={{ color: palette.primary }} />
          </button>

          <button
            type="button"
            onClick={toggleLocale}
            title={t.switchLangTitle}
            className="inline-flex items-center gap-1 rounded-xl border border-white/10 bg-white/5 px-2 py-1 font-mono-hud text-[10px] font-semibold text-slate-200 transition hover:border-white/25 hover:text-white"
          >
            <Languages className="h-3 w-3" style={{ color: palette.primary }} />
            <span>{locale === "zh" ? "EN" : "中"}</span>
          </button>

          {!isMobile && (
            <>
              <button
                type="button"
                onClick={toggleMiniHud}
                title={t.miniHudTitle}
                className={`rounded-xl border p-1.5 transition ${
                  miniHudOpen
                    ? "border-cyan-400/45 bg-cyan-500/15 text-cyan-300"
                    : "border-white/10 bg-white/5 text-slate-400 hover:text-white"
                }`}
              >
                <PanelTop className="h-3.5 w-3.5" />
              </button>
              <button
                type="button"
                onClick={togglePin}
                title={pinned ? t.pinOn : t.pinOff}
                className={`rounded-xl border p-1.5 transition ${
                  pinned
                    ? "border-cyan-400/45 bg-cyan-500/15 text-cyan-300"
                    : "border-white/10 bg-white/5 text-slate-400 hover:text-white"
                }`}
              >
                {pinned ? <Pin className="h-3.5 w-3.5" /> : <PinOff className="h-3.5 w-3.5" />}
              </button>
            </>
          )}

          <button
            type="button"
            onClick={refreshNow}
            disabled={isRefreshing}
            title={t.refreshNow}
            className="rounded-xl border border-white/10 bg-white/5 p-1.5 text-slate-300 transition hover:border-white/25 hover:text-white disabled:opacity-50"
          >
            <RefreshCw
              className={`h-3.5 w-3.5 ${isRefreshing ? "animate-spin" : ""}`}
              style={isRefreshing ? { color: palette.primary } : undefined}
            />
          </button>

          {!isMobile && (
            <button
              type="button"
              onClick={() => api.hideMainHud()}
              title={t.minimizeTitle}
              className="rounded-xl border border-white/10 bg-white/5 p-1.5 text-slate-400 transition hover:border-rose-400/40 hover:bg-rose-500/15 hover:text-rose-200"
            >
              <Minus className="h-3.5 w-3.5" />
            </button>
          )}
        </div>
      </header>

      {/* Main Scrollable Telemetry Canvas */}
      <main className="flex-1 overflow-y-auto overflow-x-hidden px-4 pb-24 pt-4">
        {error && (
          <div className="mb-3 rounded-2xl border border-rose-500/40 bg-rose-500/10 px-3 py-2 font-mono-hud text-[11px] text-rose-200">
            ERR // {error}
          </div>
        )}

        {activeTab === "pulse" && snapshot && (
          <div className="space-y-3.5">
            {visibleProviders.length > 0 ? (
              <>
                <HorizonDeck snapshot={snapshot} providers={visibleProviders} />

                <section className="space-y-2.5">
                  <div className="flex items-center justify-between px-1 font-mono-hud text-[10px] uppercase tracking-[0.14em] text-slate-500">
                    <span>{t.activeModules}</span>
                    <span>{t.onlineCount(visibleProviders.length)}</span>
                  </div>
                  {visibleProviders.map((p) => (
                    <ProviderCard key={providerKey(p.provider)} provider={p} />
                  ))}
                </section>
              </>
            ) : (
              <section className="deck-panel rounded-3xl p-5 text-center">
                <div
                  className="mx-auto flex h-11 w-11 items-center justify-center rounded-2xl border bg-slate-950/90"
                  style={{
                    borderColor: `${palette.primary}55`,
                    boxShadow: `0 0 20px ${palette.primary}28`,
                  }}
                >
                  <Gauge className="h-5 w-5" style={{ color: palette.primary }} />
                </div>
                <h2 className="mt-3 font-mono-hud text-xs font-bold tracking-[0.14em] text-slate-100">
                  {t.noProvidersTitle}
                </h2>
                <p className="mt-2 text-xs leading-relaxed text-slate-400">
                  {t.noProvidersDesc}
                </p>
                <div className="mt-4 flex items-center justify-center gap-2">
                  <button
                    type="button"
                    onClick={() => setActiveTab("health")}
                    className="rounded-xl border border-white/12 bg-white/5 px-3 py-1.5 font-mono-hud text-[11px] font-semibold text-slate-200 transition hover:border-white/25 hover:text-white"
                  >
                    {t.openDiagBtn}
                  </button>
                  <button
                    type="button"
                    onClick={() => setActiveTab("sync")}
                    style={{
                      borderColor: `${palette.primary}66`,
                      backgroundColor: `${palette.primary}1c`,
                      color: palette.primary,
                    }}
                    className="rounded-xl border px-3 py-1.5 font-mono-hud text-[11px] font-semibold transition hover:brightness-110"
                  >
                    {t.openLinkBtn}
                  </button>
                </div>
              </section>
            )}
          </div>
        )}

        {activeTab === "sessions" && (
          <SessionsView
            sessions={snapshot?.recent_sessions ?? []}
            dailyTrend={snapshot?.daily_trend ?? []}
            projects={snapshot?.project_breakdown ?? []}
          />
        )}

        {activeTab === "health" && (
          <HealthView
            providers={snapshot?.providers ?? []}
            alerts={snapshot?.alerts ?? []}
            isDemoMode={snapshot?.is_demo_mode ?? false}
            onTestAlert={sendTestAlert}
            onClearAlerts={clearAlerts}
          />
        )}

        {activeTab === "sync" && (
          <SyncPairingPanel
            runtime={runtime}
            pairingInfo={pairingInfo}
            pairedNodes={pairedNodes}
            fleet={fleet}
            selectedNodeId={selectedNodeId}
            settings={settings}
            onSelectNode={selectNode}
            onPairNode={pairNode}
            onRemoveNode={removeNode}
            onRotateToken={rotateToken}
            onRefreshFleet={refreshFleet}
            onSaveSettings={saveSettings}
          />
        )}
      </main>

      {/* Signature Floating Glass Pill Dock */}
      <div className="safe-bottom pointer-events-none fixed inset-x-0 bottom-3 z-20 flex justify-center px-4">
        <nav className="pointer-events-auto grid w-full max-w-[340px] grid-cols-4 gap-1 rounded-2xl border border-white/12 bg-[#080d18]/90 p-1.5 shadow-[0_12px_36px_rgba(0,0,0,0.85),inset_0_1px_0_rgba(255,255,255,0.08)] backdrop-blur-2xl">
          {tabs.map((tab) => {
            const Icon = tab.icon;
            const active = activeTab === tab.id;
            return (
              <button
                key={tab.id}
                type="button"
                onClick={() => setActiveTab(tab.id)}
                style={
                  active
                    ? {
                        borderColor: `${palette.primary}66`,
                        backgroundColor: `${palette.primary}20`,
                        color: palette.primary,
                        boxShadow: `0 0 16px ${palette.primary}30`,
                      }
                    : undefined
                }
                className={`relative flex flex-col items-center justify-center gap-0.5 rounded-xl border py-1.5 font-mono-hud text-[10px] font-semibold tracking-wider transition ${
                  active
                    ? ""
                    : "border-transparent text-slate-400 hover:bg-white/5 hover:text-slate-200"
                }`}
              >
                <Icon className="h-3.5 w-3.5" />
                <span>{tab.label}</span>
                {tab.badge != null && (
                  <span className="absolute right-2.5 top-1 flex h-3.5 min-w-3.5 items-center justify-center rounded-full bg-rose-500 px-1 text-[8px] font-bold text-white">
                    {tab.badge}
                  </span>
                )}
              </button>
            );
          })}
        </nav>
      </div>
    </div>
  );
}
