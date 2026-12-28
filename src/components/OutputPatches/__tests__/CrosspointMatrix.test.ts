import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";

import { CrosspointMatrix, routeCell } from "../CrosspointMatrix";

describe("routeCell", () => {
  it("routes a cue output to the clicked HW channel (0-based)", () => {
    expect(routeCell([0, 1], 0, 3)).toEqual([3, 1]);
    expect(routeCell([0, 1], 1, 0)).toEqual([0, 0]);
  });

  it("grows the array with passthrough defaults when routing beyond the end", () => {
    expect(routeCell([], 2, 5)).toEqual([0, 1, 5]);
  });
});

describe("CrosspointMatrix", () => {
  it("marks exactly the routed cells as pressed", () => {
    const html = renderToStaticMarkup(
      createElement(CrosspointMatrix, {
        patchName: "Main",
        channels: [2, 0],
        deviceChannels: 4,
        channelNames: ["L", "R"],
        onChange: () => {},
      }),
    );
    expect(html).toContain('aria-label="Crosspoint matrix for Main"');
    // row 0 routed to HW 3, row 1 routed to HW 1
    expect(html).toContain('aria-pressed="true" aria-label="Route Main cue output 1 to HW 3"');
    expect(html).toContain('aria-pressed="true" aria-label="Route Main cue output 2 to HW 1"');
    expect(html).toContain('aria-pressed="false" aria-label="Route Main cue output 1 to HW 1"');
    expect(html.match(/aria-pressed="true"/g)).toHaveLength(2);
    // channel names shown in row headers
    expect(html).toContain("1 · L");
    expect(html).toContain("2 · R");
  });

  it("falls back to passthrough when a cue output has no route", () => {
    const html = renderToStaticMarkup(
      createElement(CrosspointMatrix, {
        patchName: "P",
        channels: [],
        deviceChannels: 2,
        onChange: () => {},
      }),
    );
    // empty channels => rows default to passthrough (row i -> HW i+1)
    expect(html).toContain('aria-pressed="true" aria-label="Route P cue output 1 to HW 1"');
    expect(html).toContain('aria-pressed="true" aria-label="Route P cue output 2 to HW 2"');
  });

  it("caps the grid at 32 columns", () => {
    const html = renderToStaticMarkup(
      createElement(CrosspointMatrix, {
        patchName: "Big",
        channels: [0],
        deviceChannels: 128,
        onChange: vi.fn(),
      }),
    );
    expect(html).toContain(">32</th>");
    expect(html).not.toContain(">33</th>");
  });
});
