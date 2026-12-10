import type { Locale } from "@/lib/i18n";
import type { ProviderId, ProviderSnapshot, QuotaWindow } from "@/types/agentmeter";

export function formatTokens(count: number): string {
  if (count >= 1_000_000) {
    return `${(count / 1_000_000).toFixed(2)}M`;
  }
  if (count >= 1_000) {
    return `${(count / 1_000).toFixed(1)}K`;
  }
  return `${count}`;
}

export function formatCost(usd: number): string {
  if (usd < 0.01 && usd > 0) return "<$0.01";
  return `$${usd.toFixed(2)}`;
}

export function formatResetCountdown(quota: QuotaWindow, locale: Locale = "en"): string {
  if (quota.reset_label) return quota.reset_label;
  if (!quota.resets_at) return locale === "zh" ? "滚动窗口" : "Rolling";
  const target = new Date(quota.resets_at).getTime();
  const diffMs = target - Date.now();
  if (Number.isNaN(diffMs) || diffMs <= 0) {
    return locale === "zh" ? "即将重置" : "Resetting soon";
  }
  const mins = Math.floor(diffMs / 60_000);
  const days = Math.floor(mins / 1440);
  const hours = Math.floor((mins % 1440) / 60);
  const remMins = mins % 60;
  if (locale === "zh") {
    if (days > 0) return `${days}天${hours}时后`;
    if (hours > 0) return `${hours}时${remMins}分后`;
    return `${remMins}分钟后`;
  }
  if (days > 0) return `in ${days}d ${hours}h`;
  if (hours > 0) return `in ${hours}h ${remMins}m`;
  return `in ${remMins}m`;
}

export function formatDurationMinutes(minutes: number, locale: Locale = "en"): string {
  const clamped = Math.max(1, Math.round(minutes));
  const days = Math.floor(clamped / 1440);
  const hours = Math.floor((clamped % 1440) / 60);
  const mins = clamped % 60;
  if (locale === "zh") {
    if (days > 0) return `${days}天${hours}时`;
    if (hours > 0) return `${hours}小时${mins > 0 ? `${mins}分` : ""}`;
    return `${mins}分钟`;
  }
  if (days > 0) return `${days}d ${hours}h`;
  if (hours > 0) return `${hours}h ${mins}m`;
  return `${mins}m`;
}

export function formatRelativeTime(iso: string, locale: Locale = "en"): string {
  const diffSec = Math.max(0, Math.floor((Date.now() - new Date(iso).getTime()) / 1000));
  if (diffSec < 60) return locale === "zh" ? "刚刚" : "just now";
  const mins = Math.floor(diffSec / 60);
  if (mins < 60) return locale === "zh" ? `${mins}分钟前` : `${mins}m ago`;
  const hours = Math.floor(mins / 60);
  if (hours < 24) return locale === "zh" ? `${hours}小时前` : `${hours}h ago`;
  const days = Math.floor(hours / 24);
  return locale === "zh" ? `${days}天前` : `${days}d ago`;
}

export function providerKey(id: ProviderId): string {
  return typeof id === "string" ? id : id.custom;
}

/**
 * Returns true when a provider is enabled and actually detected on the device
 * (i.e. not marked `not_installed` or `disabled`).
 */
export function isProviderAvailable(provider: ProviderSnapshot): boolean {
  return (
    provider.enabled &&
    provider.health.status !== "not_installed" &&
    provider.health.status !== "disabled"
  );
}

export function providerAccent(id: ProviderId): {
  ring: string;
  badge: string;
  bar: string;
} {
  const key = providerKey(id);
  switch (key) {
    case "antigravity":
      return {
        ring: "#22d3ee",
        badge: "bg-cyan-500/15 text-cyan-300 border-cyan-500/30",
        bar: "from-cyan-400 to-violet-400",
      };
    case "codex":
      return {
        ring: "#34d399",
        badge: "bg-emerald-500/15 text-emerald-300 border-emerald-500/30",
        bar: "from-emerald-400 to-teal-300",
      };
    case "claude_code":
      return {
        ring: "#fb923c",
        badge: "bg-orange-500/15 text-orange-300 border-orange-500/30",
        bar: "from-orange-400 to-amber-300",
      };
    default:
      return {
        ring: "#a78bfa",
        badge: "bg-violet-500/15 text-violet-300 border-violet-500/30",
        bar: "from-violet-400 to-indigo-400",
      };
  }
}
