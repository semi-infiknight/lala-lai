import { describe, it, expect, beforeEach, afterEach, vi } from "vitest";
import {
  DEFAULT_COLUMNS,
  DEFAULT_COLUMN_CONFIG,
  buildGridCols,
  getOrderedDefs,
  getVisibleDefs,
  loadColumnConfig,
} from "../columns";

describe("column config defaults match the QLab 5 cue list", () => {
  it("shows playhead, type, number, name, target, waits, duration, continue in QLab order", () => {
    expect(DEFAULT_COLUMNS.map((d) => d.id)).toEqual([
      "playhead",
      "led",
      "type",
      "number",
      "name",
      "target",
      "pre_wait",
      "duration",
      "post_wait",
      "continue",
      "notes",
      "output",
    ]);
  });

  it("hides Notes and Output by default, like QLab 5", () => {
    expect(DEFAULT_COLUMN_CONFIG.hidden).toEqual({ notes: true, output: true });
    const visible = getVisibleDefs(DEFAULT_COLUMN_CONFIG).map((d) => d.id);
    expect(visible).toEqual([
      "playhead",
      "led",
      "type",
      "number",
      "name",
      "target",
      "pre_wait",
      "duration",
      "post_wait",
      "continue",
    ]);
  });

  it("builds a pixel grid template from the visible defs", () => {
    const cols = buildGridCols(getVisibleDefs(DEFAULT_COLUMN_CONFIG), DEFAULT_COLUMN_CONFIG);
    expect(cols).toBe("28px 20px 32px 60px 200px 180px 64px 64px 64px 36px");
  });

  it("falls back to defaults when storage is empty and keeps led after playhead on migration", () => {
    const mem = new Map<string, string>();
    vi.stubGlobal("localStorage", {
      getItem: (k: string) => mem.get(k) ?? null,
      setItem: (k: string, v: string) => void mem.set(k, v),
      removeItem: (k: string) => void mem.delete(k),
      clear: () => mem.clear(),
    });
    localStorage.clear();
    expect(loadColumnConfig()).toEqual(DEFAULT_COLUMN_CONFIG);
    localStorage.setItem(
      "lalaLai_column_config_v3",
      JSON.stringify({ widths: {}, hidden: {}, order: ["number", "led", "playhead", "name"] }),
    );
    const cfg = loadColumnConfig();
    expect(cfg.order.indexOf("led")).toBe(cfg.order.indexOf("playhead") + 1);
    expect(cfg.order.slice(0, 4)).toEqual(["number", "playhead", "led", "name"]);
    // every known column still present exactly once
    expect([...cfg.order].sort()).toEqual([...getOrderedDefs(cfg).map((d) => d.id)].sort());
  });

  afterEach(() => vi.unstubAllGlobals());
});
