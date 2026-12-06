import { useEffect, useState } from "react";
import { readCueLevels } from "../../lib/commands";

type Readout = { levels: number[] } | null;

/// Live per-cue meter for a running or paused cue's voice, on any device.
export function CueLevelMeters({ workspaceId, cueId, active, trimDb }: {
  workspaceId?: string;
  cueId: string;
  active: boolean;
  trimDb?: number;
}) {
  const [readout, setReadout] = useState<Readout>(null);

  useEffect(() => {
    if (!workspaceId || !active) { setReadout(null); return; }
    let stopped = false;
    let timer: ReturnType<typeof setTimeout>;
    const sample = async () => {
      let interval = 150;
      try {
        const levels = await readCueLevels(workspaceId, cueId);
        if (!stopped) setReadout(levels ? { levels } : null);
      } catch {
        interval = 500;
      }
      if (!stopped) timer = setTimeout(sample, interval);
    };
    void sample();
    return () => { stopped = true; clearTimeout(timer); };
  }, [workspaceId, cueId, active]);

  if (!active) return null;
  return <fieldset className="audio-map-calibration audio-map-meters">
    <legend>Cue output meter</legend>
    {!readout ? <p role="status">Waiting for a running voice…</p>
      : <>
        <p>Average level of this cue’s voice per metered channel
          {typeof trimDb === "number" && trimDb !== 0 && (
            <small> · cue trim {trimDb > 0 ? "+" : ""}{trimDb.toFixed(1)} dB applied (meter is post-trim)</small>
          )}
        </p>
        {readout.levels.map((db, index) => {
          const level = db === -Infinity ? "Below −60 dBFS" : `${db.toFixed(1)} dBFS`;
          return <div className="audio-map-meter" key={index}>
            <span>Channel {index + 1}</span>
            <meter aria-label={`Channel ${index + 1}`} aria-valuetext={level}
              min={-60} max={0} value={Math.min(0, Math.max(-60, db))} />
            <small aria-hidden="true" className={db >= 0 ? "audio-map-clip" : undefined}>
              {db >= 0 ? `${level} · Full scale` : level}
            </small>
          </div>;
        })}
      </>}
  </fieldset>;
}
