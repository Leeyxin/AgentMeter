import React, { useEffect, useState } from "react";
import QRCode from "qrcode";

interface QrCodeCardProps {
  payload: string;
  caption: string;
}

export const QrCodeCard: React.FC<QrCodeCardProps> = ({ payload, caption }) => {
  const [dataUrl, setDataUrl] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    QRCode.toDataURL(payload, {
      errorCorrectionLevel: "M",
      margin: 1,
      width: 156,
      color: {
        dark: "#eef6ff",
        light: "#060a14",
      },
    })
      .then((url) => {
        if (active) setDataUrl(url);
      })
      .catch(() => {
        if (active) setDataUrl(null);
      });
    return () => {
      active = false;
    };
  }, [payload]);

  if (!dataUrl) return null;

  return (
    <div className="flex flex-col items-center gap-1.5 rounded-2xl border border-white/10 bg-[#050811] p-2.5">
      <div className="overflow-hidden rounded-xl border border-cyan-400/30 p-1 shadow-[0_0_20px_rgba(34,211,238,0.18)]">
        <img src={dataUrl} alt="Pairing QR Code" className="h-[132px] w-[132px] block rounded-lg" />
      </div>
      <span className="font-mono-hud text-[9px] uppercase tracking-[0.18em] text-cyan-300/80">
        {caption}
      </span>
    </div>
  );
};
