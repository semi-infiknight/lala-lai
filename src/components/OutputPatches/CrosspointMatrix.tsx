// Graphical crosspoint matrix for an Output Patch — the QLab Audio Patch
// window's cue-output × device-output grid. Rows are cue outputs, columns are
// device (HW) channels; clicking a cell routes that cue output to that HW
// channel (one route per row, like a QLab crosspoint at level 1).

import type { CSSProperties } from "react";

/** Pure routing logic: set cue-output `row`'s device channel to `col` (0-based). */
export function routeCell(channels: number[], row: number, col: number): number[] {
  const next = channels.slice();
  while (next.length <= row) next.push(next.length); // passthrough default
  next[row] = col;
  return next;
}

const cellStyle: CSSProperties = {
  width: 22,
  height: 22,
  padding: 0,
  border: "1px solid var(--wc-border-strong)",
  borderRadius: 3,
  background: "var(--wc-bg-app)",
  cursor: "pointer",
};

const filledCellStyle: CSSProperties = {
  ...cellStyle,
  background: "var(--wc-accent)",
  borderColor: "var(--wc-accent)",
};

const headStyle: CSSProperties = {
  fontSize: 10,
  color: "var(--wc-text-faint)",
  textAlign: "center",
  padding: "1px 2px",
  whiteSpace: "nowrap",
};

export interface CrosspointMatrixProps {
  patchName: string;
  /** 0-based device channel per cue output (index = cue output). */
  channels: number[];
  /** Number of device (HW) output channels to show as columns. */
  deviceChannels: number;
  channelNames?: string[];
  onChange: (channels: number[]) => void;
}

export function CrosspointMatrix({
  patchName,
  channels,
  deviceChannels,
  channelNames,
  onChange,
}: CrosspointMatrixProps) {
  const rows = Math.max(channels.length, 2);
  const cols = Math.max(1, Math.min(Math.max(deviceChannels, ...channels.map((c) => c + 1)), 32));
  return (
    <div role="grid" aria-label={`Crosspoint matrix for ${patchName}`} style={{ overflowX: "auto" }}>
      <table style={{ borderCollapse: "collapse", fontSize: 11 }}>
        <thead>
          <tr>
            <th style={{ ...headStyle, textAlign: "left" }}>cue out \\ HW</th>
            {Array.from({ length: cols }, (_, j) => (
              <th key={j} style={headStyle}>{j + 1}</th>
            ))}
          </tr>
        </thead>
        <tbody>
          {Array.from({ length: rows }, (_, i) => (
            <tr key={i}>
              <th style={{ ...headStyle, textAlign: "left" }}>
                {i + 1}{channelNames?.[i] ? ` · ${channelNames[i]}` : ""}
              </th>
              {Array.from({ length: cols }, (_, j) => {
                const filled = (channels[i] ?? i) === j;
                return (
                  <td key={j} style={{ padding: 1 }}>
                    <button
                      type="button"
                      style={filled ? filledCellStyle : cellStyle}
                      aria-pressed={filled}
                      aria-label={`Route ${patchName} cue output ${i + 1} to HW ${j + 1}`}
                      title={`Cue output ${i + 1} → HW ${j + 1}`}
                      onClick={() => onChange(routeCell(channels, i, j))}
                    />
                  </td>
                );
              })}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
