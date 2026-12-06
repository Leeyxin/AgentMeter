import React, { createContext, useContext, useEffect, useMemo, useState } from "react";
import type { HudTheme } from "@/types/agentmeter";

const THEME_STORAGE_KEY = "agentmeter.theme";
const THEME_ORDER: HudTheme[] = ["aether", "apex", "monolith"];

export interface ThemePalette {
  id: HudTheme;
  primary: string;
  secondary: string;
  codexPrimary: string;
  codexSecondary: string;
  swatch: string;
}

export const THEME_PALETTES: Record<HudTheme, ThemePalette> = {
  aether: {
    id: "aether",
    primary: "#22d3ee",
    secondary: "#a78bfa",
    codexPrimary: "#34d399",
    codexSecondary: "#2dd4bf",
    swatch: "from-cyan-400 to-violet-500",
  },
  apex: {
    id: "apex",
    primary: "#ff3358",
    secondary: "#ffb020",
    codexPrimary: "#ff7a18",
    codexSecondary: "#ffd166",
    swatch: "from-rose-500 to-amber-400",
  },
  monolith: {
    id: "monolith",
    primary: "#f8fafc",
    secondary: "#b8ff2c",
    codexPrimary: "#b8ff2c",
    codexSecondary: "#e2e8f0",
    swatch: "from-slate-100 to-lime-400",
  },
};

interface ThemeContextValue {
  theme: HudTheme;
  palette: ThemePalette;
  setTheme: (next: HudTheme) => void;
  cycleTheme: () => void;
}

const ThemeContext = createContext<ThemeContextValue | null>(null);

function loadInitialTheme(): HudTheme {
  const param = new URLSearchParams(window.location.search).get("theme");
  if (param === "aether" || param === "apex" || param === "monolith") return param;
  try {
    const saved = window.localStorage.getItem(THEME_STORAGE_KEY);
    if (saved === "aether" || saved === "apex" || saved === "monolith") return saved;
  } catch {
    // ignore
  }
  return "aether";
}

export const ThemeProvider: React.FC<{ children: React.ReactNode }> = ({ children }) => {
  const [theme, setThemeState] = useState<HudTheme>(loadInitialTheme);

  const setTheme = (next: HudTheme) => {
    setThemeState(next);
    try {
      window.localStorage.setItem(THEME_STORAGE_KEY, next);
    } catch {
      // ignore
    }
  };

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
  }, [theme]);

  const value = useMemo<ThemeContextValue>(
    () => ({
      theme,
      palette: THEME_PALETTES[theme],
      setTheme,
      cycleTheme: () => {
        const idx = THEME_ORDER.indexOf(theme);
        setTheme(THEME_ORDER[(idx + 1) % THEME_ORDER.length]);
      },
    }),
    [theme],
  );

  return <ThemeContext.Provider value={value}>{children}</ThemeContext.Provider>;
};

export function useHudTheme(): ThemeContextValue {
  const ctx = useContext(ThemeContext);
  if (!ctx) {
    throw new Error("useHudTheme must be used inside ThemeProvider");
  }
  return ctx;
}
