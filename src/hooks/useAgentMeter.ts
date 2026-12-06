import { useCallback, useEffect, useState } from "react";
import { api } from "@/lib/api";
import type {
  DashboardSnapshot,
  FleetOverview,
  PairedNode,
  PairingInfo,
  PairNodeInput,
  ProviderSettings,
  RuntimeInfo,
} from "@/types/agentmeter";

export function useAgentMeter() {
  const [runtime, setRuntime] = useState<RuntimeInfo | null>(null);
  const [snapshot, setSnapshot] = useState<DashboardSnapshot | null>(null);
  const [settings, setSettings] = useState<ProviderSettings | null>(null);
  const [pairingInfo, setPairingInfo] = useState<PairingInfo | null>(null);
  const [pairedNodes, setPairedNodes] = useState<PairedNode[]>([]);
  const [fleet, setFleet] = useState<FleetOverview | null>(null);
  const [selectedNodeId, setSelectedNodeId] = useState<string>("local");
  const [pinned, setPinned] = useState<boolean>(true);
  const [miniHudOpen, setMiniHudOpen] = useState<boolean>(false);
  const [isRefreshing, setIsRefreshing] = useState<boolean>(false);
  const [error, setError] = useState<string | null>(null);

  const loadSnapshotForNode = useCallback(async (nodeId: string, forceLocalRefresh = false) => {
    setIsRefreshing(true);
    setError(null);
    try {
      const next =
        nodeId === "local"
          ? forceLocalRefresh
            ? await api.refreshSnapshot()
            : await api.getDashboardSnapshot()
          : await api.fetchRemoteSnapshot(nodeId);
      setSnapshot(next);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setIsRefreshing(false);
    }
  }, []);

  const refreshFleet = useCallback(async () => {
    try {
      const next = await api.fetchFleetOverview();
      setFleet(next);
    } catch {
      // Fleet scan errors are reflected per-node
    }
  }, []);

  useEffect(() => {
    let active = true;
    async function bootstrap() {
      try {
        const [rt, st, pair, nodes] = await Promise.all([
          api.getRuntimeInfo(),
          api.getSettings(),
          api.getPairingInfo(),
          api.listPairedNodes(),
        ]);
        if (!active) return;
        setRuntime(rt);
        setSettings(st);
        setPairingInfo(pair);
        setPairedNodes(nodes);

        const initialNode = rt.is_mobile && nodes.length > 0 ? nodes[0].id : "local";
        setSelectedNodeId(initialNode);
        await loadSnapshotForNode(initialNode, false);
        await refreshFleet();
      } catch (err) {
        if (!active) return;
        setError(err instanceof Error ? err.message : String(err));
      }
    }
    bootstrap();
    return () => {
      active = false;
    };
  }, [loadSnapshotForNode, refreshFleet]);

  useEffect(() => {
    const intervalSecs = Math.max(10, settings?.poll_interval_secs ?? 30);
    const timer = window.setInterval(() => {
      loadSnapshotForNode(selectedNodeId, false);
    }, intervalSecs * 1000);
    return () => window.clearInterval(timer);
  }, [selectedNodeId, settings?.poll_interval_secs, loadSnapshotForNode]);

  const refreshNow = useCallback(async () => {
    await loadSnapshotForNode(selectedNodeId, true);
    await refreshFleet();
  }, [selectedNodeId, loadSnapshotForNode, refreshFleet]);

  const selectNode = useCallback(
    async (nodeId: string) => {
      setSelectedNodeId(nodeId);
      await loadSnapshotForNode(nodeId, false);
    },
    [loadSnapshotForNode],
  );

  const saveSettings = useCallback(async (next: ProviderSettings) => {
    setSettings(next);
    const updated = await api.updateSettings(next);
    setSnapshot(updated);
  }, []);

  const rotateToken = useCallback(async () => {
    const next = await api.rotatePairingToken();
    setPairingInfo(next);
    return next;
  }, []);

  const pairNode = useCallback(
    async (input: PairNodeInput) => {
      const created = await api.pairRemoteNode(input);
      const nodes = await api.listPairedNodes();
      setPairedNodes(nodes);
      setSelectedNodeId(created.id);
      await loadSnapshotForNode(created.id, false);
      await refreshFleet();
      return created;
    },
    [loadSnapshotForNode, refreshFleet],
  );

  const removeNode = useCallback(
    async (nodeId: string) => {
      await api.removePairedNode(nodeId);
      const nodes = await api.listPairedNodes();
      setPairedNodes(nodes);
      if (selectedNodeId === nodeId) {
        setSelectedNodeId("local");
        await loadSnapshotForNode("local", false);
      }
      await refreshFleet();
    },
    [selectedNodeId, loadSnapshotForNode, refreshFleet],
  );

  const togglePin = useCallback(async () => {
    const next = !pinned;
    const confirmed = await api.setWindowPinned(next);
    setPinned(confirmed);
  }, [pinned]);

  const toggleMiniHud = useCallback(async () => {
    const open = await api.toggleMiniHud();
    setMiniHudOpen(open);
  }, []);

  const sendTestAlert = useCallback(async () => {
    const updated = await api.sendTestAlert();
    setSnapshot(updated);
  }, []);

  const clearAlerts = useCallback(async () => {
    const updated = await api.clearAlerts();
    setSnapshot(updated);
  }, []);

  return {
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
  };
}
