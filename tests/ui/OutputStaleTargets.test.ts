import { render, screen, waitFor } from "@testing-library/svelte";
import { flushSync } from "svelte";
import { beforeEach, expect, it, vi } from "vitest";

import Output from "../../src/lib/pages/Output.svelte";
import { session } from "../../src/lib/session.svelte";
import type { SourceAnalysis, TargetInfo } from "../../src/lib/types";

vi.mock("../../src/lib/api", () => ({
  applyTrackRules: vi.fn().mockImplementation(async (t: unknown) => t),
  cancelExport: vi.fn(),
  encoderInfo: vi.fn().mockResolvedValue({ hardware: [] }),
  estimateSize: vi.fn().mockResolvedValue(0),
  queueAdd: vi.fn().mockResolvedValue(1),
  onExportProgress: vi.fn().mockResolvedValue(() => {}),
  previewTargets: vi.fn(),
}));

import { previewTargets } from "../../src/lib/api";

beforeEach(() => {
  vi.clearAllMocks();
  session.analysis = {
    kind: "dvd",
    name: "X",
    path: "E:\\",
    titles: [],
    warnings: [],
    unreadable: [],
  } as unknown as SourceAnalysis;
  session.selection = {
    kind: "movie",
    provider: "tmdb",
    id: "1",
    title: "Film",
    year: 2000,
    season: 0,
    disc: 1,
    series: null,
    movie: null,
  } as never;
  session.plan = { items: [] } as never;
  session.targetDir = "F:\\Archiv";
  session.mediaDir = "";
});

// The archive preview is answered off the main thread now; a slow answer to
// an older quality choice must not overwrite the newer one.
it("zeigt nach schnellem Qualitätswechsel die Vorschau der letzten Wahl", async () => {
  const resolvers: ((t: TargetInfo[]) => void)[] = [];
  vi.mocked(previewTargets).mockImplementation(
    () => new Promise<TargetInfo[]>((r) => resolvers.push(r)),
  );
  render(Output);
  await waitFor(() => expect(resolvers.length).toBe(1));
  session.profile = { ...session.profile, codec: "h264" } as never;
  flushSync();
  await waitFor(() => expect(resolvers.length).toBe(2));

  // Newest answer first: one file exists. Then the stale answer: none.
  resolvers[1]!([{ path: "F:\\a.mkv", exists: true }]);
  await waitFor(() => expect(screen.queryByText(/existieren bereits/)).not.toBeNull());
  resolvers[0]!([{ path: "F:\\a.mkv", exists: false }]);
  await new Promise((r) => setTimeout(r, 0));
  expect(screen.queryByText(/existieren bereits/)).not.toBeNull();
});
