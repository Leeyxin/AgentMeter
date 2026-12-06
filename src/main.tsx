import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { MiniHudBar } from "@/components/MiniHudBar";
import { I18nProvider } from "@/lib/i18n";
import { ThemeProvider } from "@/lib/theme";
import "./index.css";

class RootErrorBoundary extends React.Component<
  { children: React.ReactNode },
  { error: Error | null }
> {
  state = { error: null as Error | null };

  static getDerivedStateFromError(error: Error) {
    return { error };
  }

  render() {
    if (this.state.error) {
      return (
        <div className="flex h-full flex-col items-center justify-center bg-[#060911] p-6 text-center font-mono text-xs text-rose-300">
          <div className="font-bold">AgentMeter UI Recovery</div>
          <p className="mt-2 max-w-xs break-all text-slate-400">{this.state.error.message}</p>
        </div>
      );
    }
    return this.props.children;
  }
}

const params = new URLSearchParams(window.location.search);
const isMiniMode = params.get("mode") === "mini";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <RootErrorBoundary>
      <ThemeProvider>
        <I18nProvider>{isMiniMode ? <MiniHudBar /> : <App />}</I18nProvider>
      </ThemeProvider>
    </RootErrorBoundary>
  </React.StrictMode>,
);
