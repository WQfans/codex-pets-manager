import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useEffect, useMemo, useState } from "react";

import type {
  CcpetsConfig,
  CcpetsEvent,
  CcpetsState,
  ClaudeIntegrationStatus,
  DownloadHistoryEvent,
  InstalledPet,
} from "./types";

const defaultConfig: CcpetsConfig = {
  activeSlug: null,
  overlayVisible: true,
  alwaysOnTop: true,
  clickThrough: false,
  size: 160,
  position: null,
};

export function App() {
  if (window.location.pathname === "/overlay") {
    return <OverlayApp />;
  }

  return <ManagerApp />;
}

function ManagerApp() {
  const [pets, setPets] = useState<InstalledPet[]>([]);
  const [codexPets, setCodexPets] = useState<InstalledPet[]>([]);
  const [history, setHistory] = useState<DownloadHistoryEvent[]>([]);
  const [events, setEvents] = useState<CcpetsEvent[]>([]);
  const [config, setConfig] = useState<CcpetsConfig>(defaultConfig);
  const [state, setState] = useState<CcpetsState | null>(null);
  const [claude, setClaude] = useState<ClaudeIntegrationStatus | null>(null);
  const [selectedSlug, setSelectedSlug] = useState<string | null>(null);
  const [installText, setInstallText] = useState("");
  const [importPath, setImportPath] = useState("");
  const [busy, setBusy] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  const selected = useMemo(
    () => pets.find((pet) => pet.slug === selectedSlug) ?? pets[0] ?? null,
    [pets, selectedSlug],
  );

  async function refresh() {
    const [nextPets, nextCodexPets, nextHistory, nextEvents, nextConfig, nextState, nextClaude] =
      await Promise.all([
        invoke<InstalledPet[]>("scan_pets"),
        invoke<InstalledPet[]>("scan_codex_pets"),
        invoke<{ events: DownloadHistoryEvent[] }>("read_history"),
        invoke<CcpetsEvent[]>("recent_events"),
        invoke<CcpetsConfig>("get_config"),
        invoke<CcpetsState>("get_state"),
        invoke<ClaudeIntegrationStatus>("claude_status"),
      ]);

    setPets(nextPets);
    setCodexPets(nextCodexPets);
    setHistory(nextHistory.events);
    setEvents(nextEvents);
    setConfig(nextConfig);
    setState(nextState);
    setClaude(nextClaude);
    setSelectedSlug((current) => current ?? nextConfig.activeSlug ?? nextPets[0]?.slug ?? null);
  }

  async function runAction(label: string, action: () => Promise<unknown>) {
    setBusy(label);
    setMessage(null);
    try {
      await action();
      await refresh();
      setMessage(`${label} complete`);
    } catch (error) {
      setMessage(error instanceof Error ? error.message : String(error));
    } finally {
      setBusy(null);
    }
  }

  useEffect(() => {
    void refresh().catch((error) => setMessage(String(error)));
  }, []);

  return (
    <main className="shell">
      <header className="topbar">
        <div>
          <h1>CCPets</h1>
          <p>Claude Code companion pets with Petdex-compatible packs</p>
        </div>
        <div className="toolbar">
          <button onClick={() => void refresh()} disabled={busy !== null}>
            Refresh
          </button>
          <button onClick={() => void openUrl("https://petdex.crafter.run")}>Petdex</button>
        </div>
      </header>

      {message ? <div className="message">{message}</div> : null}

      <section className="install-panel">
        <div>
          <label htmlFor="install">Petdex command or slug</label>
          <input
            id="install"
            value={installText}
            onChange={(event) => setInstallText(event.target.value)}
            placeholder="npx petdex install boba"
          />
        </div>
        <button
          disabled={!installText.trim() || busy !== null}
          onClick={() =>
            void runAction("Install", () =>
              installText.includes(" ")
                ? invoke("install_from_petdex_command", { command: installText })
                : invoke("install_from_petdex_slug", { slug: installText }),
            )
          }
        >
          Install
        </button>
      </section>

      <div className="grid">
        <section className="panel">
          <h2>Pets</h2>
          {pets.length === 0 ? <p className="empty">No CCPets installed yet.</p> : null}
          <div className="pet-list">
            {pets.map((pet) => (
              <button
                className={`pet-row ${selected?.slug === pet.slug ? "active" : ""}`}
                key={pet.slug}
                onClick={() => setSelectedSlug(pet.slug)}
              >
                <span>{pet.displayName ?? pet.slug}</span>
                <small>{pet.status}</small>
              </button>
            ))}
          </div>
        </section>

        <section className="panel detail">
          <h2>Selected</h2>
          {selected ? (
            <>
              <div className="pet-title">
                <strong>{selected.displayName ?? selected.slug}</strong>
                <span>{config.activeSlug === selected.slug ? "Active" : selected.status}</span>
              </div>
              <p className="path">{selected.path}</p>
              {selected.problem ? <p className="error">{selected.problem}</p> : null}
              <div className="actions">
                <button onClick={() => void runAction("Select", () => invoke("select_pet", { slug: selected.slug }))}>
                  Select
                </button>
                <button onClick={() => void invoke("open_pet_folder", { slug: selected.slug })}>
                  Open Folder
                </button>
                <button
                  onClick={() => void runAction("Reinstall", () => invoke("reinstall_pet", { slug: selected.slug }))}
                >
                  Reinstall
                </button>
                <button
                  className="danger"
                  onClick={() => void runAction("Uninstall", () => invoke("uninstall_pet", { slug: selected.slug }))}
                >
                  Uninstall
                </button>
              </div>
            </>
          ) : (
            <p className="empty">Select a pet to manage it.</p>
          )}
        </section>
      </div>

      <div className="grid lower">
        <section className="panel">
          <h2>Import</h2>
          <label htmlFor="import-path">Pet folder path</label>
          <input
            id="import-path"
            value={importPath}
            onChange={(event) => setImportPath(event.target.value)}
            placeholder="/Users/me/.codex/pets/boba"
          />
          <button
            disabled={!importPath.trim() || busy !== null}
            onClick={() => void runAction("Import", () => invoke("import_pet", { path: importPath }))}
          >
            Import Folder
          </button>
          {codexPets.length > 0 ? (
            <div className="mini-list">
              <strong>Detected Codex pets</strong>
              {codexPets.slice(0, 6).map((pet) => (
                <button
                  key={pet.slug}
                  onClick={() => void runAction("Import", () => invoke("import_pet", { path: pet.path }))}
                >
                  {pet.displayName ?? pet.slug}
                </button>
              ))}
            </div>
          ) : null}
        </section>

        <section className="panel">
          <h2>Claude Code</h2>
          <p>{claude?.hooksInstalled ? "Hooks installed" : "Hooks not installed"}</p>
          <p className="path">{claude?.settingsPath}</p>
          <button onClick={() => void runAction("Install hooks", () => invoke("install_claude_hooks", {}))}>
            Install Hooks
          </button>
          <div className="actions">
            <button onClick={() => void invoke("show_overlay")}>Show Overlay</button>
            <button onClick={() => void invoke("hide_overlay")}>Hide Overlay</button>
          </div>
        </section>
      </div>

      <div className="grid lower">
        <section className="panel">
          <h2>State</h2>
          <p>Mood: {state?.mood ?? "idle"}</p>
          <p>Last event: {state?.lastEvent ?? "none"}</p>
          <div className="actions">
            {["SessionStart", "UserPromptSubmit", "PreToolUse", "PostToolUse", "Stop", "Notification"].map(
              (event) => (
                <button key={event} onClick={() => void runAction(event, () => invoke("handle_hook_event", { event }))}>
                  {event}
                </button>
              ),
            )}
          </div>
        </section>

        <section className="panel">
          <h2>Recent Events</h2>
          <div className="event-list">
            {events.map((event) => (
              <div key={`${event.timestamp}-${event.event}`}>
                <strong>{event.event}</strong>
                <span>{event.mood}</span>
              </div>
            ))}
          </div>
          <h2>History</h2>
          <div className="event-list">
            {history.slice(0, 5).map((item) => (
              <div key={`${item.timestamp}-${item.slug}-${item.action}`}>
                <strong>{item.slug}</strong>
                <span>{item.action}</span>
              </div>
            ))}
          </div>
        </section>
      </div>
    </main>
  );
}

function OverlayApp() {
  const [pets, setPets] = useState<InstalledPet[]>([]);
  const [state, setState] = useState<CcpetsState | null>(null);

  async function refresh() {
    const [nextPets, nextState] = await Promise.all([
      invoke<InstalledPet[]>("scan_pets"),
      invoke<CcpetsState>("get_state"),
    ]);
    setPets(nextPets);
    setState(nextState);
  }

  useEffect(() => {
    void refresh();
    const timer = window.setInterval(() => void refresh(), 1200);
    return () => window.clearInterval(timer);
  }, []);

  const pet = pets.find((item) => item.slug === state?.activeSlug) ?? pets[0] ?? null;
  const sprite = pet ? convertFileSrc(`${pet.path}/spritesheet.${pet.spritesheetType ?? "webp"}`) : null;

  return (
    <main className="overlay-shell">
      {pet && sprite ? (
        <>
          <img src={sprite} alt="" />
          <div className="overlay-label">
            <strong>{pet.displayName ?? pet.slug}</strong>
            <span>{state?.mood ?? "idle"}</span>
          </div>
        </>
      ) : (
        <div className="overlay-empty">ccpets</div>
      )}
    </main>
  );
}
