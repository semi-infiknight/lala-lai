// moveSelection / cutSelection — the Edit/View menu operations that move or
// remove the current selection. The Tauri bridge is mocked; the workspace
// store is real (zustand works fine in the node environment).

import { describe, it, expect, beforeEach, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));
vi.mock("@tauri-apps/plugin-dialog", () => ({
  confirm: vi.fn().mockResolvedValue(true),
  message: vi.fn(),
}));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: vi.fn() }));

import { moveSelection, cutSelection } from "../cueOperations";
import { useWorkspaceStore } from "../../stores/workspaceStore";

function seedCues(ids: string[], selected: string[]) {
  useWorkspaceStore.setState({
    cues: ids.map((id) => ({ id, cue_type: "audio", number: id, name: id }) as never),
    selectedCueId: selected[0] ?? null,
    selectedCueIds: selected,
    activeCueListId: "list-1",
    workspaceInfo: { instance_id: "ws-1" } as never,
    generalPrefs: { confirm_before_delete: false } as never,
  });
}

beforeEach(() => {
  invokeMock.mockReset();
  invokeMock.mockResolvedValue(undefined);
  useWorkspaceStore.setState({ historyNotice: null });
});

describe("moveSelection", () => {
  it("moves a single selected cue up by inserting before the row above", async () => {
    seedCues(["a", "b", "c"], ["b"]);
    await moveSelection(() => {}, -1);
    expect(invokeMock).toHaveBeenCalledWith("move_cues", { ids: ["b"], beforeId: "a" });
  });

  it("moves a selection down by inserting before the row after the one below", async () => {
    seedCues(["a", "b", "c", "d"], ["b"]);
    await moveSelection(() => {}, 1);
    expect(invokeMock).toHaveBeenCalledWith("move_cues", { ids: ["b"], beforeId: "d" });
  });

  it("moves to the end (beforeId null) when moving down past the last row", async () => {
    seedCues(["a", "b", "c"], ["b"]);
    await moveSelection(() => {}, 1);
    // anchor=1, target=3 which is past the end → null
    expect(invokeMock).toHaveBeenCalledWith("move_cues", { ids: ["b"], beforeId: null });
  });

  it("is a no-op at the top edge when moving up", async () => {
    seedCues(["a", "b"], ["a"]);
    await moveSelection(() => {}, -1);
    expect(invokeMock).not.toHaveBeenCalled();
  });

  it("moves the whole multi-selection preserving id order", async () => {
    seedCues(["a", "b", "c", "d"], ["c", "b"]);
    await moveSelection(() => {}, -1);
    expect(invokeMock).toHaveBeenCalledWith("move_cues", { ids: ["c", "b"], beforeId: "a" });
  });
});

describe("cutSelection", () => {
  it("copies the selection then deletes it (single cue path)", async () => {
    seedCues(["a", "b"], ["b"]);
    await cutSelection(() => {}, false);
    const names = invokeMock.mock.calls.map((c) => c[0]);
    expect(names).toEqual(["copy_cue", "remove_cue"]);
    expect(invokeMock.mock.calls[0][1]).toEqual({ cueId: "b" });
    expect(invokeMock.mock.calls[1][1]).toEqual({ workspaceId: "ws-1", listId: "list-1", cueId: "b" });
  });
});

import { togglePauseSelected, previewSelected } from "../cueOperations";

function seedCueState(id: string, state: string) {
  useWorkspaceStore.setState({
    cues: [{ id, cue_type: "audio", number: "1", name: id, state } as never],
    selectedCueId: id,
    selectedCueIds: [id],
    activeCueListId: "list-1",
    workspaceInfo: { instance_id: "ws-1" } as never,
    generalPrefs: { confirm_before_delete: false } as never,
  });
}

describe("togglePauseSelected (QLab 5 P)", () => {
  it("pauses a running selected cue", async () => {
    seedCueState("a", "running");
    await togglePauseSelected(() => {});
    expect(invokeMock).toHaveBeenCalledWith("pause_cue", { cueId: "a" });
  });

  it("resumes a paused selected cue", async () => {
    seedCueState("a", "paused");
    await togglePauseSelected(() => {});
    expect(invokeMock).toHaveBeenCalledWith("resume_cue", { cueId: "a" });
  });

  it("does nothing for a standby cue", async () => {
    seedCueState("a", "standby");
    await togglePauseSelected(() => {});
    expect(invokeMock).not.toHaveBeenCalled();
  });
});

describe("previewSelected (QLab 5 V)", () => {
  it("starts an audition preview on the audition device", async () => {
    seedCueState("a", "standby");
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "get_machine_audio_config") return Promise.resolve({ audition_device_id: "dev-1" });
      if (cmd === "preview_cue") return Promise.resolve("voice-1");
      return Promise.resolve(undefined);
    });
    await previewSelected(() => {});
    expect(invokeMock).toHaveBeenCalledWith("preview_cue", expect.objectContaining({
      cueId: "a", deviceId: "dev-1", monitorDb: 0,
    }));
  });

  it("stops the running preview when pressed again", async () => {
    seedCueState("a", "standby");
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "get_machine_audio_config") return Promise.resolve({ audition_device_id: "dev-1" });
      if (cmd === "preview_cue") return Promise.resolve("voice-1");
      if (cmd === "audition_running") return Promise.resolve(true);
      return Promise.resolve(undefined);
    });
    await previewSelected(() => {});
    await previewSelected(() => {});
    expect(invokeMock).toHaveBeenCalledWith("stop_preview", { voiceId: "voice-1" });
  });
});
