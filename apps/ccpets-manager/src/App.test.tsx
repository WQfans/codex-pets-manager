import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { App } from "./App";

vi.mock("@tauri-apps/api/core", () => ({
  convertFileSrc: (path: string) => path,
  invoke: vi.fn((command: string) => {
    switch (command) {
      case "scan_pets":
      case "scan_codex_pets":
      case "recent_events":
        return Promise.resolve([]);
      case "read_history":
        return Promise.resolve({ events: [] });
      case "get_config":
        return Promise.resolve({
          activeSlug: null,
          overlayVisible: true,
          alwaysOnTop: true,
          clickThrough: false,
          size: 160,
          position: null,
        });
      case "get_state":
        return Promise.resolve({
          activeSlug: null,
          mood: "idle",
          lastEvent: null,
          updatedAt: new Date().toISOString(),
        });
      case "claude_status":
        return Promise.resolve({
          settingsPath: "/tmp/.claude/settings.json",
          settingsExists: false,
          hooksInstalled: false,
        });
      default:
        return Promise.resolve(null);
    }
  }),
}));

vi.mock("@tauri-apps/plugin-opener", () => ({
  openUrl: vi.fn(),
}));

describe("App", () => {
  it("renders manager empty state and disables install without input", async () => {
    render(<App />);

    expect(await screen.findByText("No CCPets installed yet.")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Install" })).toBeDisabled();
  });

  it("shows Claude Code integration status", async () => {
    render(<App />);

    expect(await screen.findByText("Hooks not installed")).toBeInTheDocument();
  });
});
