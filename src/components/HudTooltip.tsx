import React, { useCallback, useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { useHudTheme } from "@/lib/theme";

interface HudTooltipProps {
  title?: string;
  content: string;
  children: React.ReactNode;
  className?: string;
}

interface Coords {
  top: number;
  left: number;
  placement: "top" | "bottom";
}

const TOOLTIP_WIDTH = 224;
const VIEWPORT_MARGIN = 10;

/**
 * Viewport-clamped floating HUD tooltip rendered via portal so it never clips
 * inside narrow desktop popovers or scrollable panels.
 */
export const HudTooltip: React.FC<HudTooltipProps> = ({
  title,
  content,
  children,
  className = "",
}) => {
  const { palette } = useHudTheme();
  const triggerRef = useRef<HTMLSpanElement | null>(null);
  const [open, setOpen] = useState(false);
  const [coords, setCoords] = useState<Coords | null>(null);

  const computeCoords = useCallback(() => {
    const el = triggerRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const centerX = rect.left + rect.width / 2;
    const maxLeft = Math.max(VIEWPORT_MARGIN, window.innerWidth - TOOLTIP_WIDTH - VIEWPORT_MARGIN);
    const left = Math.max(VIEWPORT_MARGIN, Math.min(maxLeft, centerX - TOOLTIP_WIDTH / 2));

    const preferTop = rect.top > 108;
    const top = preferTop ? rect.top - 8 : rect.bottom + 8;
    setCoords({
      top,
      left,
      placement: preferTop ? "top" : "bottom",
    });
  }, []);

  const show = () => {
    computeCoords();
    setOpen(true);
  };

  const hide = () => {
    setOpen(false);
  };

  useEffect(() => {
    if (!open) return;
    const handleScrollOrResize = () => computeCoords();
    window.addEventListener("scroll", handleScrollOrResize, true);
    window.addEventListener("resize", handleScrollOrResize);
    return () => {
      window.removeEventListener("scroll", handleScrollOrResize, true);
      window.removeEventListener("resize", handleScrollOrResize);
    };
  }, [open, computeCoords]);

  return (
    <>
      <span
        ref={triggerRef}
        onMouseEnter={show}
        onMouseLeave={hide}
        onFocus={show}
        onBlur={hide}
        className={`inline-flex max-w-full cursor-help ${className}`}
      >
        {children}
      </span>

      {open &&
        coords &&
        createPortal(
          <div
            role="tooltip"
            style={{
              position: "fixed",
              left: `${coords.left}px`,
              top: `${coords.top}px`,
              width: `${TOOLTIP_WIDTH}px`,
              transform: coords.placement === "top" ? "translateY(-100%)" : "translateY(0)",
              borderColor: `${palette.primary}55`,
              boxShadow: `0 12px 30px rgba(0, 0, 0, 0.85), 0 0 18px ${palette.primary}22`,
            }}
            className="pointer-events-none z-50 rounded-xl border bg-[#070b15]/95 px-3 py-2 text-left backdrop-blur-xl"
          >
            {title && (
              <div
                className="font-mono-hud text-[10px] font-bold tracking-wider"
                style={{ color: palette.primary }}
              >
                {title}
              </div>
            )}
            <p className="mt-0.5 text-[11px] leading-relaxed text-slate-200">{content}</p>
          </div>,
          document.body,
        )}
    </>
  );
};
