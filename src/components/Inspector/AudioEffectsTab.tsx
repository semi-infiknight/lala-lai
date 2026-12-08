import { useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import type { AudioCueData, CueEffect } from "../../lib/types";
import { audioUnitList, ladspaListPlugins, type AudioUnitInfo, type LadspaPluginInfo } from "../../lib/commands";
import { isMac } from "../../lib/shortcuts";
import { Grid2, NumberInput, Section, inputStyle } from "./Field";
import "./audioEffects.css";

const MAX_EFFECTS = 8;

const defaults = {
  high_pass: { name: "High-pass", effect: { kind: "high_pass", enabled: true, frequency_hz: 80 } },
  low_pass: { name: "Low-pass", effect: { kind: "low_pass", enabled: true, frequency_hz: 8000 } },
  peak: { name: "Peaking EQ", effect: { kind: "peak", enabled: true, frequency_hz: 1000, gain_db: -3, q: 1 } },
} as const;

const effectName = (effect: CueEffect) =>
  effect.kind === "external" ? (effect.label || "External plug-in") : defaults[effect.kind].name;

export function AudioEffectsTab({ cue, onSave }: {
  cue: AudioCueData;
  onSave: (change: Partial<AudioCueData>) => void;
}) {
  return (
    <Section title="Cue audio effects" hint="Effects run from top to bottom. Cutoff and peaking EQ gain edits on enabled effects apply during playback. Changes to the chain take effect on the next start.">
      <OrderedAudioEffects effects={cue.audio_effects ?? []} onChange={audio_effects => onSave({ audio_effects })} />
    </Section>
  );
}

/** Pick an external plug-in: a native Audio Unit on macOS, or a LADSPA
 *  library anywhere. Calls `onPick` with the ready-made `external` effect. */
function ExternalPluginPicker({ onPick, onClose }: {
  onPick: (effect: CueEffect) => void;
  onClose: () => void;
}) {
  const [units, setUnits] = useState<AudioUnitInfo[]>([]);
  const [unitId, setUnitId] = useState("");
  const [plugins, setPlugins] = useState<LadspaPluginInfo[]>([]);
  const [pluginKey, setPluginKey] = useState("");
  const [library, setLibrary] = useState("");
  const [error, setError] = useState("");

  useEffect(() => {
    if (!isMac) return;
    audioUnitList().then(setUnits).catch(() => setUnits([]));
  }, []);

  const pickUnit = () => {
    const unit = units.find(u => u.id === unitId);
    if (!unit) return;
    onPick({
      kind: "external",
      id: crypto.randomUUID(),
      enabled: true,
      library: unit.id,
      label: unit.name,
      controls: unit.parameters.map(p => p.default),
    });
  };

  const browseLibrary = async () => {
    setError("");
    const path = await open({
      multiple: false,
      filters: [
        { name: "Plug-in library", extensions: isMac ? ["dylib", "so", "bundle"] : ["dll", "so", "dylib"] },
      ],
    });
    if (!path || typeof path !== "string") return;
    try {
      const found = await ladspaListPlugins(path);
      setLibrary(path);
      setPlugins(found);
      setPluginKey(found.length > 0 ? `${path}#${found[0].label}` : "");
    } catch (e) {
      setError(String(e));
    }
  };

  const pickPlugin = () => {
    const [path, label] = pluginKey.split("#");
    const plugin = plugins.find(p => p.label === label && library === path);
    if (!plugin) return;
    onPick({
      kind: "external",
      id: crypto.randomUUID(),
      enabled: true,
      library: path,
      label: `${plugin.name} (${plugin.maker})`.trim(),
      controls: plugin.ports.filter(p => p.is_control && p.is_input).map(p => Math.max(p.lower, 0)),
    });
  };

  return (
    <div className="cue-effect" style={{ padding: 8 }}>
      {isMac && (
        <div className="cue-effect-controls">
          <select aria-label="Audio Unit" value={unitId} style={inputStyle}
            onChange={e => setUnitId(e.currentTarget.value)}>
            <option value="" disabled>Audio Unit…</option>
            {units.map(u => <option key={u.id} value={u.id}>{u.name} — {u.manufacturer}{u.version ? ` ${u.version}` : ""}</option>)}
          </select>
          <button type="button" disabled={!unitId} onClick={pickUnit}>Add</button>
        </div>
      )}
      <div className="cue-effect-controls">
        <button type="button" onClick={browseLibrary}>Browse LADSPA library…</button>
        {plugins.length > 0 && (
          <>
            <select aria-label="LADSPA plug-in" value={pluginKey} style={inputStyle}
              onChange={e => setPluginKey(e.currentTarget.value)}>
              {plugins.map(p => <option key={p.label} value={`${library}#${p.label}`}>{p.name}</option>)}
            </select>
            <button type="button" disabled={!pluginKey} onClick={pickPlugin}>Add</button>
          </>
        )}
        <button type="button" onClick={onClose}>Cancel</button>
      </div>
      {error && <div style={{ color: "var(--wc-error, #c33)", fontSize: 11 }}>{error}</div>}
    </div>
  );
}

export function OrderedAudioEffects({ effects, onChange: save }: {
  effects: CueEffect[];
  onChange: (effects: CueEffect[]) => void;
}) {
  const [pickerOpen, setPickerOpen] = useState(false);
  const replace = (index: number, effect: CueEffect) =>
    save(effects.map((current, i) => i === index ? effect : current));

  function move(index: number, delta: number) {
    const next = [...effects];
    const destination = index + delta;
    [next[index], next[destination]] = [next[destination], next[index]];
    save(next);
  }

  return (
    <>
      <div className="cue-effect-controls">
        <select aria-label="Add audio effect" value="" style={inputStyle} disabled={effects.length >= MAX_EFFECTS}
          onChange={event => {
            const kind = event.currentTarget.value;
            if (kind === "external_picker") {
              setPickerOpen(true);
              return;
            }
            const entry = defaults[kind as keyof typeof defaults];
            save([...effects, { ...entry.effect, id: crypto.randomUUID() } as CueEffect]);
          }}>
          <option value="" disabled>{effects.length >= MAX_EFFECTS ? "Eight effects added" : "Add audio effect…"}</option>
          {Object.entries(defaults).map(([kind, { name }]) => <option key={kind} value={kind}>{name}</option>)}
          <option value="external_picker">External plug-in (LADSPA / Audio Unit)…</option>
        </select>
      </div>
      {pickerOpen && (
        <ExternalPluginPicker
          onPick={effect => { save([...effects, effect]); setPickerOpen(false); }}
          onClose={() => setPickerOpen(false)}
        />
      )}
      {effects.map((effect, index) => (
        <fieldset key={effect.id} className="cue-effect">
          <legend>{effectName(effect)}</legend>
          <div className="cue-effect-controls">
            <label><input type="checkbox" checked={effect.enabled}
              onChange={event => replace(index, { ...effect, enabled: event.currentTarget.checked })} /> Enabled</label>
            <button type="button" aria-label={`Move effect ${index + 1} up`} disabled={index === 0}
              onClick={() => move(index, -1)}>↑</button>
            <button type="button" aria-label={`Move effect ${index + 1} down`} disabled={index === effects.length - 1}
              onClick={() => move(index, 1)}>↓</button>
            <button type="button" aria-label={`Remove effect ${index + 1}`}
              onClick={() => save(effects.filter((_, i) => i !== index))}>Remove</button>
          </div>
          {effect.kind === "external" ? (
            <>
              <div style={{ fontSize: 11, color: "var(--wc-text-faint)", marginBottom: 4 }}>
                {effect.library.startsWith("au:") ? "Audio Unit" : "LADSPA library"}: {effect.library}
              </div>
              <Grid2>
                {effect.controls.map((value, port) => (
                  <label key={port}>Control {port + 1}
                    <NumberInput value={value} step={0.01} min={-1e9} max={1e9}
                      onCommit={v => replace(index, {
                        ...effect,
                        controls: effect.controls.map((c, i) => i === port ? v : c),
                      })} />
                  </label>
                ))}
              </Grid2>
            </>
          ) : (
            <Grid2>
              <label>Frequency (Hz)
                <NumberInput value={effect.frequency_hz} step={1} min={20} max={20000}
                  onCommit={frequency_hz => replace(index, { ...effect, frequency_hz })} />
              </label>
              {effect.kind === "peak" && <>
                <label>Gain (dB)
                  <NumberInput value={effect.gain_db} step={0.1} min={-12} max={12}
                    onCommit={gain_db => replace(index, { ...effect, gain_db })} />
                </label>
                <label>Q
                  <NumberInput value={effect.q} step={0.1} min={0.3} max={6}
                    onCommit={q => replace(index, { ...effect, q })} />
                </label>
              </>}
            </Grid2>
          )}
        </fieldset>
      ))}
    </>
  );
}
