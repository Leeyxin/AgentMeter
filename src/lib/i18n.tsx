import React, { createContext, useContext, useEffect, useMemo, useState } from "react";

export type Locale = "zh" | "en";

const STORAGE_KEY = "agentmeter.locale";

const zh = {
  // Header & Dock
  simBadge: "演示",
  pinOn: "取消窗口置顶",
  pinOff: "窗口置顶",
  minimizeTitle: "最小化到菜单栏",
  miniHudTitle: "切换超薄悬浮条",
  themeTitle: "切换 HUD 主题皮肤",
  refreshNow: "立即刷新遥测数据",
  switchLangTitle: "切换中 / English",
  tabDeck: "仪表",
  tabFlux: "会话",
  tabDiag: "诊断",
  tabLink: "互联",

  // Horizon Deck & Burn Rate
  liveCount: (n: number) => `${n} 运行中`,
  standby: "待机",
  ready: "就绪",
  fluxToday: "今日通量",
  cacheHit: "缓存命中",
  apiEquiv: "等效成本",
  activeModules: "活跃遥测模块",
  onlineCount: (n: number) => `${n} 在线`,
  noProvidersTitle: "暂未检测到本地 Agent",
  noProvidersDesc:
    "本机未检测到 Antigravity 或 Codex。安装并使用对应工具后仪表将自动出现，也可前往诊断页查看探测路径或配对远程桌面。",
  openDiagBtn: "查看诊断",
  openLinkBtn: "互联与设置",
  burnIdle: "静默待机",
  burnSafe: "安全 · 可撑至重置",
  burnCaution: "注意 · 速率偏高",
  burnOverburn: "预警 · 重置前触顶",
  burnRateUnit: "%/时",
  etaEmpty: (label: string) => `约 ${label} 耗尽`,

  // Provider Card & Fuel Bar
  activeTag: (n: number) => `${n} 活跃`,
  eqSuffix: "等效",
  cacheLabel: "缓存",
  logsLabel: "条日志",
  rollingLabel: "滚动窗口",
  resettingSoon: "即将重置",

  // Sessions & 7-Day Trend & Projects
  trendTitle: "7 天通量波形",
  trendTotal: "7日总计",
  projectsTitle: "项目消耗归因榜",
  noProjects: "暂无项目归因统计",
  noSessions: "暂未索引到会话记录，运行 Antigravity 或 Codex 后将自动显示。",
  recentStreams: "近期会话流",
  sessionCount: (n: number) => `${n} 个会话`,
  turnsUnit: "轮",
  opsUnit: "次工具",

  // Health & Alerts
  alertsTitle: "跨端实时预警流",
  testAlertBtn: "测试通知",
  clearAlertsBtn: "清空",
  noAlerts: "暂无预警事件 — 当低配额、重置回血或长任务完工时自动推送。",
  privacyTitle: "零正文隐私保护盾",
  privacyDesc:
    "仅采集白名单内的数值指标与项目目录名。原始 Prompt、思考过程、代码内容及账号凭据绝不落盘或同步。",
  simNotice: "当前处于演示预览模式 — 检测到本机日志或配对桌面节点后将自动切换为实时数据。",
  statusOnline: "在线",
  statusPartial: "部分可用",
  statusMuted: "已停用",
  statusUnlinked: "未检测到",
  statusOffline: "离线",

  // Sync, Themes, Fleet & Settings
  themeSectionTitle: "HUD 主题皮肤",
  themeAether: "赛博青",
  themeApex: "F1 赤红",
  themeMonolith: "极简点阵",
  fleetTitle: "多设备舰队总览",
  fleetRefresh: "刷新舰队",
  fleetNodesStat: (online: number, total: number) => `${online}/${total} 在线`,
  syncNodeTitle: "同步服务 // 局域网 & Tailscale",
  syncOnline: "运行中",
  syncOffline: "已停止",
  syncDesc: "用 Android 端扫码或复制 JSON 即可在同 Wi-Fi / Tailscale 下直连。",
  qrScanHint: "Android 扫码配对",
  endpointUrl: "访问地址",
  pairingToken: "配对令牌",
  copyTokenTitle: "复制令牌",
  rotateTokenTitle: "轮换令牌",
  copyPairingJson: "复制 Android 配对 JSON",
  copiedPairingJson: "已复制配对信息，可直接粘贴到 Android",
  pairedNodesTitle: "已配对桌面节点",
  thisDevice: (host: string) => `本机 (${host})`,
  localTag: "本机",
  unpairTitle: "移除节点",
  pairFormTitle: "配对 Mac / Windows 节点",
  pasteJsonPlaceholder: "粘贴桌面端复制的配对 JSON...",
  parseBtn: "解析",
  labelPlaceholder: "备注名称（例如：Mac Mini · Tailscale）",
  urlPlaceholder: "http://192.168.x.x:48712 或 Tailscale 地址",
  tokenPlaceholder: "配对令牌 (am_...)",
  pairSubmitting: "正在校验并配对...",
  pairSubmit: "验证并配对桌面节点",
  parsedJsonOk: "已解析配对信息，点击下方按钮验证连接。",
  parsedJsonErr: "配对 JSON 格式无效，请从桌面端直接复制。",
  pairedSuccess: (name: string) => `已成功配对：${name}`,
  providersTitle: "系统与提醒设置",
  languageLabel: "界面语言 / Language",
  shortcutLabel: "全局唤起快捷键",
  autostartLabel: "开机自动启动",
  alertsEnabledLabel: "低配额 / 回血 / 完工系统通知",
  lowQuotaThresholdLabel: "低配额预警阈值",
  providerAntigravity: "Antigravity (反重力)",
  providerCodex: "OpenAI Codex",
  demoFallback: "无本机数据时启用演示兜底",

  // Mini HUD
  miniExpandTitle: "展开完整 HUD",

  // Hover Metric Tooltips
  tipLiveBadge: "过去 15 分钟内存在活动的 AI Agent 会话数量；无活跃任务时显示待机。",
  tipHorizonGauge:
    "当前选中 Agent 主配额窗口的剩余百分比。Codex 读取服务端精确值；反重力在未安装 agy CLI 时为基于本地日志的估算值。",
  tipBurnForecast:
    "根据近期消耗斜率推算每小时消耗配额速度（%/时）及预计耗尽倒计时，并与重置时间对比判断是否会在刷新前触顶。",
  tipFluxToday:
    "今日所有已启用 Agent 累计消耗的总 Token 数（新输入 + 缓存命中读取 + 模型输出）。",
  tipCacheHit:
    "命中 Prompt Cache 的输入 Token 占总输入的比例。越高代表上下文复用越好，越省配额和费用。",
  tipApiEquiv:
    "按对应模型公开 API 单价（含缓存折扣）折算的今日等效美元金额，方便衡量订阅套餐性价比。",
  tipQuotaBar:
    "24 格分段电量条，每格约代表 4.2% 剩余额度。余量低于 38% 亮琥珀色、低于 18% 亮绯红预警。",
  tipResetCountdown:
    "该滚动配额窗口预计恢复/重置的剩余时间。Codex 来自服务端精确时间戳；反重力本地模式按窗口内最早活跃会话时间推算。",
  tipProviderCache: "该 Agent 今日所有会话的平均 Prompt 缓存命中率。",
  tipProviderLogs: "已扫描索引的本地会话日志文件数，以及最近一次本地扫描耗时（毫秒）。",
  tipTrendChart: "统计近 7 天每日会话总 Token 消耗与等效费用，鼠标移到柱体上可查看当天详情。",
  tipProjectBoard:
    "仅按项目目录名（脱敏处理，不存完整路径）汇总各仓库的累计 Token 消耗与缓存命中率。",
  tipSessionTurns: "模型推理响应轮次（Model Turns）与 Agent 调用终端/文件工具的总次数。",
  tipSessionCache: "本次会话的 Prompt 缓存命中率，越高说明长上下文复用效率越高。",
  tipFleetStats: "汇总本机与所有已配对 Mac / Windows 设备的活跃会话数、今日总通量与等效成本。",
};

const en: typeof zh = {
  // Header & Dock
  simBadge: "SIM",
  pinOn: "Unpin window",
  pinOff: "Pin window on top",
  minimizeTitle: "Minimize to menu bar / tray",
  miniHudTitle: "Toggle Mini Floating HUD Bar",
  themeTitle: "Cycle HUD Skin",
  refreshNow: "Refresh telemetry now",
  switchLangTitle: "Switch 中文 / English",
  tabDeck: "Deck",
  tabFlux: "Flux",
  tabDiag: "Diag",
  tabLink: "Link",

  // Horizon Deck & Burn Rate
  liveCount: (n: number) => `${n} LIVE`,
  standby: "STANDBY",
  ready: "READY",
  fluxToday: "FLUX TODAY",
  cacheHit: "CACHE HIT",
  apiEquiv: "API EQUIV",
  activeModules: "ACTIVE TELEMETRY MODULES",
  onlineCount: (n: number) => `${n} ONLINE`,
  noProvidersTitle: "NO LOCAL AGENTS DETECTED",
  noProvidersDesc:
    "Neither Antigravity nor Codex was detected on this device. Gauges appear automatically once installed, or open Diag / Link to inspect paths or pair a desktop node.",
  openDiagBtn: "Open Diag",
  openLinkBtn: "Link & Settings",
  burnIdle: "IDLE",
  burnSafe: "SAFE · SURVIVES RESET",
  burnCaution: "CAUTION · ELEVATED BURN",
  burnOverburn: "OVERBURN · HITS CAP EARLY",
  burnRateUnit: "%/hr",
  etaEmpty: (label: string) => `~${label} left`,

  // Provider Card & Fuel Bar
  activeTag: (n: number) => `${n} ACTIVE`,
  eqSuffix: "eq.",
  cacheLabel: "CACHE",
  logsLabel: "LOGS",
  rollingLabel: "Rolling",
  resettingSoon: "Resetting soon",

  // Sessions & 7-Day Trend & Projects
  trendTitle: "7-DAY FLUX WAVEFORM",
  trendTotal: "7D TOTAL",
  projectsTitle: "PROJECT ATTRIBUTION",
  noProjects: "No project attribution yet",
  noSessions: "NO TELEMETRY STREAMS INDEXED YET.",
  recentStreams: "RECENT AGENT STREAMS",
  sessionCount: (n: number) => `${n} SESSIONS`,
  turnsUnit: "T",
  opsUnit: " OPS",

  // Health & Alerts
  alertsTitle: "CROSS-DEVICE ALERT FEED",
  testAlertBtn: "Test Push",
  clearAlertsBtn: "Clear",
  noAlerts: "No alerts yet — triggers automatically on low quota, refill, or task completion.",
  privacyTitle: "ZERO-CONTENT PRIVACY SHIELD",
  privacyDesc:
    "Allowlisted numeric telemetry & workspace basenames only. Raw prompts, thinking text, and credentials never touch SQLite or sync endpoints.",
  simNotice: "SIMULATION MODE ACTIVE — connect local provider logs or pair a desktop node.",
  statusOnline: "ONLINE",
  statusPartial: "PARTIAL",
  statusMuted: "MUTED",
  statusUnlinked: "UNLINKED",
  statusOffline: "OFFLINE",

  // Sync, Themes, Fleet & Settings
  themeSectionTitle: "HUD SKINS",
  themeAether: "Aether Cyan",
  themeApex: "Apex Red",
  themeMonolith: "Monolith Dot",
  fleetTitle: "MULTI-DEVICE FLEET",
  fleetRefresh: "Scan Fleet",
  fleetNodesStat: (online: number, total: number) => `${online}/${total} ONLINE`,
  syncNodeTitle: "SYNC NODE // LAN & TAILSCALE",
  syncOnline: "ONLINE",
  syncOffline: "OFFLINE",
  syncDesc:
    "Scan the QR code or copy JSON from Android over the same Wi-Fi or Tailscale tailnet.",
  qrScanHint: "SCAN FROM ANDROID",
  endpointUrl: "Endpoint URL",
  pairingToken: "Pairing Token",
  copyTokenTitle: "Copy token",
  rotateTokenTitle: "Rotate token",
  copyPairingJson: "Copy Pairing JSON for Android",
  copiedPairingJson: "Copied Pairing Payload for Android",
  pairedNodesTitle: "Paired Desktop Nodes",
  thisDevice: (host: string) => `This Device (${host})`,
  localTag: "local",
  unpairTitle: "Unpair node",
  pairFormTitle: "Pair a Mac / Windows Node",
  pasteJsonPlaceholder: "Paste pairing JSON from desktop...",
  parseBtn: "Parse",
  labelPlaceholder: "Label (e.g. Mac Mini · Tailscale)",
  urlPlaceholder: "http://192.168.x.x:48712 or http://100.x.x.x:48712",
  tokenPlaceholder: "Pairing Bearer Token (am_...)",
  pairSubmitting: "Verifying & Pairing...",
  pairSubmit: "Verify & Pair Desktop Node",
  parsedJsonOk: "Parsed desktop pairing payload — click below to verify.",
  parsedJsonErr: "Invalid pairing JSON. Copy directly from desktop AgentMeter.",
  pairedSuccess: (name: string) => `Paired successfully with ${name}!`,
  providersTitle: "System & Alert Settings",
  languageLabel: "Language / 界面语言",
  shortcutLabel: "Global Toggle Shortcut",
  autostartLabel: "Launch at Login",
  alertsEnabledLabel: "Low Quota / Refill / Task Alerts",
  lowQuotaThresholdLabel: "Low Quota Alert Threshold",
  providerAntigravity: "Antigravity (反重力)",
  providerCodex: "OpenAI Codex",
  demoFallback: "Demo Preview Fallback",

  // Mini HUD
  miniExpandTitle: "Expand full HUD",

  // Hover Metric Tooltips
  tipLiveBadge: "Number of AI agent sessions active within the last 15 minutes; shows STANDBY when idle.",
  tipHorizonGauge:
    "Remaining percentage of the selected agent's primary quota window. Codex uses exact server limits; Antigravity shows a local estimate until `agy` CLI is installed.",
  tipBurnForecast:
    "Estimated hourly quota consumption rate (%/hr) and time until empty, compared against the next reset window to flag SAFE vs OVERBURN.",
  tipFluxToday:
    "Total tokens processed today across all enabled agents (uncached input + cached prompt reads + output).",
  tipCacheHit:
    "Percentage of input tokens served from Prompt Cache. Higher means better context reuse and lower quota burn.",
  tipApiEquiv:
    "Estimated USD cost today at public API list pricing (including cache discounts), useful for gauging subscription value.",
  tipQuotaBar:
    "24-cell segmented quota meter (~4.2% remaining per cell). Shifts to amber below 38% and crimson below 18%.",
  tipResetCountdown:
    "Estimated time until this rolling quota window refills. Codex uses exact server timestamps; Antigravity local mode anchors to the earliest session in the window.",
  tipProviderCache: "Average Prompt Cache hit rate across this agent's sessions today.",
  tipProviderLogs: "Number of indexed local session logs and the duration of the latest scan in milliseconds.",
  tipTrendChart: "Daily token flux and API-equivalent cost over the last 7 days. Hover any bar for daily details.",
  tipProjectBoard:
    "Token consumption and cache efficiency grouped by workspace directory basename (paths are redacted for privacy).",
  tipSessionTurns: "Model inference turns and total tool calls executed during this agent session.",
  tipSessionCache: "Prompt Cache hit rate for this individual session.",
  tipFleetStats: "Combined active sessions, today's token flux, and equivalent cost across this device and all paired desktops.",
};

export type Messages = typeof zh;

interface I18nContextValue {
  locale: Locale;
  t: Messages;
  setLocale: (next: Locale) => void;
  toggleLocale: () => void;
}

const I18nContext = createContext<I18nContextValue | null>(null);

function detectInitialLocale(): Locale {
  const param = new URLSearchParams(window.location.search).get("lang");
  if (param === "zh" || param === "en") return param;
  try {
    const saved = window.localStorage.getItem(STORAGE_KEY);
    if (saved === "zh" || saved === "en") return saved;
  } catch {
    // Ignore storage failures
  }
  if (typeof navigator !== "undefined" && navigator.language.toLowerCase().startsWith("zh")) {
    return "zh";
  }
  return "en";
}

export const I18nProvider: React.FC<{ children: React.ReactNode }> = ({ children }) => {
  const [locale, setLocaleState] = useState<Locale>(detectInitialLocale);

  const setLocale = (next: Locale) => {
    setLocaleState(next);
    try {
      window.localStorage.setItem(STORAGE_KEY, next);
    } catch {
      // Ignore storage failures
    }
  };

  useEffect(() => {
    document.documentElement.lang = locale === "zh" ? "zh-CN" : "en";
  }, [locale]);

  const value = useMemo<I18nContextValue>(
    () => ({
      locale,
      t: locale === "zh" ? zh : en,
      setLocale,
      toggleLocale: () => setLocale(locale === "zh" ? "en" : "zh"),
    }),
    [locale],
  );

  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
};

export function useI18n(): I18nContextValue {
  const ctx = useContext(I18nContext);
  if (!ctx) {
    throw new Error("useI18n must be used within I18nProvider");
  }
  return ctx;
}
