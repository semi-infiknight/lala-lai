// Lala Lai brand mark — an art-deco spotlight fan behind a GO triangle, with a
// gold stage-light dot and a vermillion 劇 hanko seal (劇団ララライ / Gekidan Rararai).
// Source artwork: docs/design/lala-lai-logo-app-icon-1024.svg.
// Clip IDs are made unique per instance so multiple marks can coexist.

const KANJI_FONT = "'Hiragino Sans','Hiragino Kaku Gothic ProN','Yu Gothic','Noto Sans CJK JP','Noto Sans JP',sans-serif";

import { useId } from "react";

export function LalaLaiMark({ size = 20 }: { size?: number }) {
  const uid = useId().replace(/[^a-zA-Z0-9-]/g, "");
  const clip = `${uid}-clip`;
  return (
    <svg width={size} height={size} viewBox="0 0 1024 1024" fill="none" xmlns="http://www.w3.org/2000/svg" aria-label="Lala Lai">
      <defs>
        <clipPath id={clip}>
          <rect x="0" y="0" width="1024" height="1024" rx="204.8" />
        </clipPath>
      </defs>
      <rect x="0" y="0" width="1024" height="1024" rx="204.8" fill="#12343D" />
      <g clipPath={`url(#${clip})`}>
        <polygon points="512,512 -412,1152 -596,968" fill="#E9B44C" />
        <polygon points="512,512 434,1224 358,1010" fill="#E9B44C" />
        <polygon points="512,512 1216,872 1360,726" fill="#E9B44C" />
      </g>
      <polygon points="452,338 452,742 764,540" fill="#E8672E" />
      <polygon points="428,314 428,718 740,516" fill="#F5EAD3" />
      <circle cx="330" cy="300" r="52" fill="#E9B44C" />
      <rect x="684" y="684" width="256" height="256" rx="48" fill="#C0392B" />
      <text
        x="812" y="818" textAnchor="middle" dominantBaseline="central"
        fontSize="158" fontWeight={700} fill="#F5EAD3" fontFamily={KANJI_FONT}
      >劇</text>
    </svg>
  );
}
