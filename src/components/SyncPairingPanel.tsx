import React, { useMemo, useState } from "react";
import {
  Bell,
  Check,
  Copy,
  Keyboard,
  Languages,
  Laptop,
  Palette,
  Plus,
  Radar,
  RefreshCw,
  Server,
  Smartphone,
  Trash2,
} from "lucide-react";
import { HudTooltip } from "@/components/HudTooltip";
import { QrCodeCard } from "@/components/QrCodeCard";
import { formatCost, formatTokens } from "@/lib/format";
import { useI18n } from "@/lib/i18n";
import { THEME_PALETTES, useHudTheme } from "@/lib/theme";
import type {
  FleetOverview,
  HudTheme,
  PairedNode,
  PairingInfo,
  PairNodeInput,
  ProviderSettings,
  RuntimeInfo,
} from "@/types/agentmeter";

interface SyncPairingPanelProps {
  runtime: RuntimeInfo | null;
  pairingInfo: PairingInfo | null;
  pairedNodes: PairedNode[];
  fleet: FleetOverview | null;
  selectedNodeId: string;
  settings: ProviderSettings | null;
  onSelectNode: (nodeId: string) => Promise<void>;
  onPairNode: (input: PairNodeInput) => Promise<PairedNode>;
  onRemoveNode: (nodeId: string) => Promise<void>;
  onRotateToken: () => Promise<PairingInfo>;
  onRefreshFleet: () => Promise<void>;
  onSaveSettings: (next: ProviderSettings) => Promise<void>;
}

export const SyncPairingPanel: React.FC<SyncPairingPanelProps> = ({
  runtime,
  pairingInfo,
  pairedNodes,
  fleet,
  selectedNodeId,
  settings,
  onSelectNode,
  onPairNode,
  onRemoveNode,
  onRotateToken,
  onRefreshFleet,
  onSaveSettings,
}) => {
  const { locale, t, setLocale } = useI18n();
  const { theme, setTheme } = useHudTheme();
  const [copiedKey, setCopiedKey] = useState<string | null>(null);
  const [endpointUrl, setEndpointUrl] = useState("");
  const [token, setToken] = useState("");
  const [label, setLabel] = useState("");
  const [pasteJson, setPasteJson] = useState("");
  const [pairStatus, setPairStatus] = useState<string | null>(null);
  const [pairingBusy, setPairingBusy] = useState(false);

  const isMobile = runtime?.is_mobile ?? false;

  const pairingPayloadJson = useMemo(() => {
    if (!pairingInfo) return "";
    return JSON.stringify({
      hostname: pairingInfo.hostname,
      endpoint_url: pairingInfo.endpoint_url,
      token: pairingInfo.token,
    });
  }, [pairingInfo]);

  const copyText = async (key: string, value: string) => {
    try {
      await navigator.clipboard.writeText(value);
      setCopiedKey(key);
      window.setTimeout(() => setCopiedKey(null), 1800);
    } catch {
      // Clipboard fallback ignored
    }
  };

  const handleImportJson = () => {
    try {
      const parsed = JSON.parse(pasteJson.trim()) as Partial<PairingInfo>;
      if (parsed.endpoint_url) setEndpointUrl(parsed.endpoint_url);
      if (parsed.token) setToken(parsed.token);
      if (parsed.hostname) setLabel(parsed.hostname);
      setPairStatus(t.parsedJsonOk);
    } catch {
      setPairStatus(t.parsedJsonErr);
    }
  };

  const handlePairSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setPairingBusy(true);
    setPairStatus(null);
    try {
      const node = await onPairNode({
        label: label.trim() || undefined,
        endpoint_url: endpointUrl.trim(),
        token: token.trim(),
      });
      setEndpointUrl("");
      setToken("");
      setLabel("");
      setPasteJson("");
      setPairStatus(t.pairedSuccess(node.label));
    } catch (err) {
      setPairStatus(err instanceof Error ? err.message : String(err));
    } finally {
      setPairingBusy(false);
    }
  };

  const toggleSetting = async (field: keyof ProviderSettings) => {
    if (!settings) return;
    const current = settings[field];
    if (typeof current !== "boolean") return;
    await onSaveSettings({ ...settings, [field]: !current });
  };

  const updateThreshold = async (val: number) => {
    if (!settings) return;
    await onSaveSettings({ ...settings, low_quota_threshold_percent: val });
  };

  const themeOptions: Array<{ id: HudTheme; name: string }> = [
    { id: "aether", name: t.themeAether },
    { id: "apex", name: t.themeApex },
    { id: "monolith", name: t.themeMonolith },
  ];

  return (
    <div className="space-y-3.5">
      {/* HUD Skins + Language Selector */}
      <div className="deck-panel space-y-3 rounded-2xl p-3.5">
        <div>
          <div className="flex items-center gap-2 text-xs font-semibold text-slate-100">
            <Palette className="h-4 w-4 text-cyan-400" />
            <span>{t.themeSectionTitle}</span>
          </div>
          <div className="mt-2 grid grid-cols-3 gap-1.5">
            {themeOptions.map((opt) => {
              const active = theme === opt.id;
              const p = THEME_PALETTES[opt.id];
              return (
                <button
                  key={opt.id}
                  type="button"
                  onClick={() => setTheme(opt.id)}
                  className={`flex flex-col items-center gap-1.5 rounded-xl border p-2 text-[10px] font-mono-hud transition ${
                    active
                      ? "border-white/40 bg-white/10 text-white"
                      : "border-slate-800 bg-[#050811] text-slate-400 hover:border-slate-700 hover:text-slate-200"
                  }`}
                >
                  <span className={`h-2.5 w-full rounded-full bg-gradient-to-r ${p.swatch}`} />
                  <span className="truncate">{opt.name}</span>
                </button>
              );
            })}
          </div>
        </div>

        <div className="flex items-center justify-between gap-2 border-t border-white/5 pt-2.5">
          <div className="flex items-center gap-2 text-xs font-medium text-slate-200">
            <Languages className="h-4 w-4 text-cyan-400" />
            <span>{t.languageLabel}</span>
          </div>
          <div className="flex rounded-xl border border-slate-800 bg-[#050811] p-0.5 font-mono-hud text-[11px]">
            <button
              type="button"
              onClick={() => setLocale("zh")}
              className={`rounded-lg px-2.5 py-1 transition ${
                locale === "zh"
                  ? "bg-cyan-500/20 text-cyan-200 border border-cyan-400/40"
                  : "text-slate-400 hover:text-slate-200"
              }`}
            >
              中文
            </button>
            <button
              type="button"
              onClick={() => setLocale("en")}
              className={`rounded-lg px-2.5 py-1 transition ${
                locale === "en"
                  ? "bg-cyan-500/20 text-cyan-200 border border-cyan-400/40"
                  : "text-slate-400 hover:text-slate-200"
              }`}
            >
              English
            </button>
          </div>
        </div>
      </div>

      {/* Multi-Device Fleet Radar */}
      {fleet && (
        <div className="deck-panel rounded-2xl p-3.5">
          <div className="flex items-center justify-between gap-2">
            <div className="flex items-center gap-2">
              <Radar className="h-4 w-4 text-emerald-400" />
              <h3 className="font-mono-hud text-[11px] font-bold tracking-wider text-slate-100">
                {t.fleetTitle}
              </h3>
            </div>
            <div className="flex items-center gap-2">
              <span className="font-mono-hud text-[10px] text-emerald-300">
                {t.fleetNodesStat(fleet.online_nodes, fleet.total_nodes)}
              </span>
              <button
                type="button"
                onClick={onRefreshFleet}
                className="rounded-lg border border-white/10 bg-white/5 px-2 py-0.5 font-mono-hud text-[10px] text-slate-300 hover:text-white"
              >
                {t.fleetRefresh}
              </button>
            </div>
          </div>

          <HudTooltip title={t.fleetTitle} content={t.tipFleetStats} className="mt-2.5 w-full">
            <div className="grid w-full grid-cols-3 gap-1.5 rounded-xl border border-white/5 bg-[#04060d] p-2 text-center font-mono-hud">
              <div>
                <div className="text-[9px] text-slate-500">ACTIVE</div>
                <div className="text-xs font-bold text-emerald-300">
                  {fleet.total_active_sessions}
                </div>
              </div>
              <div>
                <div className="text-[9px] text-slate-500">FLUX</div>
                <div className="text-xs font-bold text-slate-100">
                  {formatTokens(fleet.total_today_tokens)}
                </div>
              </div>
              <div>
                <div className="text-[9px] text-slate-500">EQUIV</div>
                <div className="text-xs font-bold text-cyan-300">
                  {formatCost(fleet.total_estimated_cost_usd)}
                </div>
              </div>
            </div>
          </HudTooltip>

          <div className="mt-2.5 space-y-1.5">
            {fleet.nodes.map((n) => (
              <button
                key={n.node_id}
                type="button"
                onClick={() => onSelectNode(n.node_id)}
                className={`flex w-full items-center justify-between gap-2 rounded-xl border px-3 py-2 text-left text-xs transition ${
                  selectedNodeId === n.node_id
                    ? "border-cyan-400/50 bg-cyan-500/12 text-white"
                    : "border-slate-800 bg-[#050811]/80 text-slate-300 hover:border-slate-700"
                }`}
              >
                <div className="min-w-0">
                  <div className="flex items-center gap-1.5">
                    <span
                      className={`h-1.5 w-1.5 rounded-full ${
                        n.online ? "bg-emerald-400" : "bg-rose-400"
                      }`}
                    />
                    <span className="truncate font-semibold">
                      {n.label.replace(/\.local$/, "")}
                    </span>
                    <span className="rounded bg-white/5 px-1 py-0.5 font-mono-hud text-[9px] uppercase text-slate-400">
                      {n.is_local ? t.localTag : n.platform}
                    </span>
                  </div>
                  <div className="mt-0.5 truncate font-mono-hud text-[10px] text-slate-400">
                    {n.tray_summary}
                  </div>
                </div>
                <div className="shrink-0 text-right font-mono-hud text-[10px]">
                  <div className="font-bold text-slate-100">{formatTokens(n.today_tokens)}</div>
                  <div className="text-emerald-300">{formatCost(n.estimated_cost_usd)}</div>
                </div>
              </button>
            ))}
          </div>
        </div>
      )}

      {/* Desktop embedded sync server + Scannable QR Code */}
      {!isMobile && pairingInfo && (
        <div className="deck-panel deck-panel-glow-cyan overflow-hidden rounded-2xl p-3.5">
          <div className="flex items-center justify-between gap-2">
            <div className="flex min-w-0 items-center gap-2">
              <Server className="h-4 w-4 shrink-0 text-cyan-400" />
              <h3 className="truncate font-mono-hud text-[11px] font-bold tracking-wider text-slate-100">
                {t.syncNodeTitle}
              </h3>
            </div>
            <span
              className={`shrink-0 rounded-full px-2 py-0.5 font-mono-hud text-[9px] font-bold uppercase ${
                pairingInfo.server_running
                  ? "bg-emerald-500/15 text-emerald-300 border border-emerald-400/35"
                  : "bg-slate-800 text-slate-400"
              }`}
            >
              {pairingInfo.server_running ? t.syncOnline : t.syncOffline}
            </span>
          </div>

          <p className="mt-1.5 text-[11px] leading-relaxed text-slate-400">{t.syncDesc}</p>

          <div className="mt-3 flex flex-col gap-3">
            <div className="flex justify-center">
              <QrCodeCard payload={pairingPayloadJson} caption={t.qrScanHint} />
            </div>

            <div className="flex w-full min-w-0 flex-col gap-2 text-[11px]">
              <div className="flex w-full min-w-0 items-center justify-between gap-2 rounded-xl bg-slate-950/75 px-2.5 py-2">
                <div className="min-w-0 flex-1">
                  <div className="text-[9px] uppercase tracking-wider text-slate-500">
                    {t.endpointUrl}
                  </div>
                  <div className="truncate font-mono-hud text-slate-200">
                    {pairingInfo.endpoint_url}
                  </div>
                </div>
                <button
                  type="button"
                  onClick={() => copyText("url", pairingInfo.endpoint_url)}
                  className="shrink-0 rounded-lg border border-slate-700 p-1.5 text-slate-300 hover:bg-slate-800"
                >
                  {copiedKey === "url" ? (
                    <Check className="h-3.5 w-3.5 text-emerald-400" />
                  ) : (
                    <Copy className="h-3.5 w-3.5" />
                  )}
                </button>
              </div>

              <div className="flex w-full min-w-0 items-center justify-between gap-2 rounded-xl bg-slate-950/75 px-2.5 py-2">
                <div className="min-w-0 flex-1">
                  <div className="text-[9px] uppercase tracking-wider text-slate-500">
                    {t.pairingToken}
                  </div>
                  <div className="truncate font-mono-hud text-slate-200">{pairingInfo.token}</div>
                </div>
                <div className="flex shrink-0 items-center gap-1">
                  <button
                    type="button"
                    onClick={() => copyText("token", pairingInfo.token)}
                    className="rounded-lg border border-slate-700 p-1.5 text-slate-300 hover:bg-slate-800"
                    title={t.copyTokenTitle}
                  >
                    {copiedKey === "token" ? (
                      <Check className="h-3.5 w-3.5 text-emerald-400" />
                    ) : (
                      <Copy className="h-3.5 w-3.5" />
                    )}
                  </button>
                  <button
                    type="button"
                    onClick={() => onRotateToken()}
                    className="rounded-lg border border-slate-700 p-1.5 text-slate-300 hover:bg-slate-800"
                    title={t.rotateTokenTitle}
                  >
                    <RefreshCw className="h-3.5 w-3.5" />
                  </button>
                </div>
              </div>

              <button
                type="button"
                onClick={() => copyText("json", pairingPayloadJson)}
                className="flex w-full items-center justify-center gap-1.5 rounded-xl border border-cyan-500/30 bg-cyan-500/15 px-3 py-2 text-[11px] font-medium text-cyan-200 hover:bg-cyan-500/25"
              >
                {copiedKey === "json" ? (
                  <>
                    <Check className="h-3.5 w-3.5 shrink-0" />
                    <span className="truncate">{t.copiedPairingJson}</span>
                  </>
                ) : (
                  <>
                    <Smartphone className="h-3.5 w-3.5 shrink-0" />
                    <span className="truncate">{t.copyPairingJson}</span>
                  </>
                )}
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Pair a Remote Node Form */}
      <div className="deck-panel rounded-2xl p-3.5">
        <div className="flex items-center gap-2">
          <Laptop className="h-4 w-4 text-violet-400" />
          <h3 className="text-xs font-semibold text-slate-100">{t.pairedNodesTitle}</h3>
        </div>

        {pairedNodes.length > 0 && (
          <div className="mt-2.5 space-y-1.5">
            {pairedNodes.map((n) => (
              <div
                key={n.id}
                className="flex items-center justify-between gap-2 rounded-xl border border-slate-800 bg-slate-950/60 px-3 py-2 text-xs text-slate-300"
              >
                <div className="min-w-0">
                  <div className="truncate font-medium">{n.label}</div>
                  <div className="truncate font-mono-hud text-[10px] text-slate-400">
                    {n.endpoint_url} · {n.transport}
                  </div>
                </div>
                <button
                  type="button"
                  onClick={() => onRemoveNode(n.id)}
                  className="rounded-lg p-1 text-slate-400 hover:bg-slate-800 hover:text-rose-400"
                  title={t.unpairTitle}
                >
                  <Trash2 className="h-3.5 w-3.5" />
                </button>
              </div>
            ))}
          </div>
        )}

        <form onSubmit={handlePairSubmit} className="mt-3 space-y-2 border-t border-white/5 pt-3">
          <div className="text-[11px] font-medium text-slate-300">{t.pairFormTitle}</div>
          <div className="flex gap-1.5">
            <input
              type="text"
              value={pasteJson}
              onChange={(e) => setPasteJson(e.target.value)}
              placeholder={t.pasteJsonPlaceholder}
              className="flex-1 rounded-lg border border-slate-800 bg-slate-950 px-2.5 py-1.5 text-[11px] text-slate-200 placeholder:text-slate-500 focus:border-cyan-500/60 focus:outline-none"
            />
            <button
              type="button"
              onClick={handleImportJson}
              className="rounded-lg border border-slate-700 bg-slate-800 px-2.5 py-1.5 text-[11px] text-slate-200 hover:bg-slate-700"
            >
              {t.parseBtn}
            </button>
          </div>
          <input
            type="text"
            value={label}
            onChange={(e) => setLabel(e.target.value)}
            placeholder={t.labelPlaceholder}
            className="w-full rounded-lg border border-slate-800 bg-slate-950 px-2.5 py-1.5 text-[11px] text-slate-200 placeholder:text-slate-500 focus:border-cyan-500/60 focus:outline-none"
          />
          <input
            type="url"
            required
            value={endpointUrl}
            onChange={(e) => setEndpointUrl(e.target.value)}
            placeholder={t.urlPlaceholder}
            className="w-full rounded-lg border border-slate-800 bg-slate-950 px-2.5 py-1.5 font-mono-hud text-[11px] text-slate-200 placeholder:text-slate-500 focus:border-cyan-500/60 focus:outline-none"
          />
          <input
            type="password"
            required
            value={token}
            onChange={(e) => setToken(e.target.value)}
            placeholder={t.tokenPlaceholder}
            className="w-full rounded-lg border border-slate-800 bg-slate-950 px-2.5 py-1.5 font-mono-hud text-[11px] text-slate-200 placeholder:text-slate-500 focus:border-cyan-500/60 focus:outline-none"
          />
          <button
            type="submit"
            disabled={pairingBusy}
            className="flex w-full items-center justify-center gap-1.5 rounded-xl border border-violet-500/40 bg-violet-500/20 py-2 text-xs font-medium text-violet-200 hover:bg-violet-500/30 disabled:opacity-50"
          >
            <Plus className="h-3.5 w-3.5" />
            {pairingBusy ? t.pairSubmitting : t.pairSubmit}
          </button>
          {pairStatus && <p className="text-[11px] text-cyan-300">{pairStatus}</p>}
        </form>
      </div>

      {/* System, Alerts & Provider Toggles */}
      {settings && (
        <div className="deck-panel rounded-2xl p-3.5">
          <h3 className="text-xs font-semibold text-slate-100">{t.providersTitle}</h3>

          {!isMobile && runtime?.global_shortcut && (
            <div className="mt-2.5 flex items-center justify-between rounded-xl bg-slate-950/60 px-3 py-2 text-xs">
              <span className="inline-flex items-center gap-1.5 text-slate-300">
                <Keyboard className="h-3.5 w-3.5 text-cyan-400" />
                {t.shortcutLabel}
              </span>
              <kbd className="rounded-md border border-white/15 bg-white/10 px-2 py-0.5 font-mono-hud text-[10px] font-bold text-cyan-200">
                {runtime.global_shortcut}
              </kbd>
            </div>
          )}

          {/* Low Quota Alert Threshold Slider */}
          <div className="mt-2 rounded-xl bg-slate-950/60 px-3 py-2.5 text-xs">
            <div className="flex items-center justify-between">
              <span className="inline-flex items-center gap-1.5 text-slate-200">
                <Bell className="h-3.5 w-3.5 text-amber-400" />
                {t.lowQuotaThresholdLabel}
              </span>
              <span className="font-mono-hud font-bold text-amber-300">
                {Math.round(settings.low_quota_threshold_percent)}%
              </span>
            </div>
            <input
              type="range"
              min={5}
              max={50}
              step={5}
              value={Math.round(settings.low_quota_threshold_percent)}
              onChange={(e) => updateThreshold(Number(e.target.value))}
              className="mt-2 w-full accent-amber-400"
            />
          </div>

          <div className="mt-2 space-y-2 text-xs">
            {(
              [
                ["alerts_enabled", t.alertsEnabledLabel],
                ...(!isMobile ? ([["autostart_enabled", t.autostartLabel]] as Array<[keyof ProviderSettings, string]>) : []),
                ["antigravity_enabled", t.providerAntigravity],
                ["codex_enabled", t.providerCodex],
                ["demo_mode_fallback", t.demoFallback],
              ] as Array<[keyof ProviderSettings, string]>
            ).map(([key, name]) => {
              const checked = Boolean(settings[key]);
              return (
                <label
                  key={key}
                  className="flex cursor-pointer items-center justify-between rounded-xl bg-slate-950/60 px-3 py-2"
                >
                  <span className="text-slate-200">{name}</span>
                  <input
                    type="checkbox"
                    checked={checked}
                    onChange={() => toggleSetting(key)}
                    className="h-4 w-4 accent-cyan-400"
                  />
                </label>
              );
            })}
          </div>
        </div>
      )}
    </div>
  );
};
