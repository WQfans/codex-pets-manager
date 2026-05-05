# CCPets Design

Date: 2026-05-05

## Goal

Build `ccpets`, a Claude Code companion pet system with an external floating pet window, a desktop manager, and compatibility with Petdex/Codex pet packages.

Claude Code does not currently expose a stable API for injecting animated UI into its main interface. CCPets integrates through supported Claude Code settings and hooks, then renders the pet in its own transparent always-on-top window.

## Product Shape

CCPets is a Tauri desktop app with two windows:

- Manager window: installs pets, imports local Petdex/Codex pet folders, selects the active pet, configures Claude Code integration, and previews states.
- Overlay window: a small transparent floating desktop pet that reacts to Claude Code events.

The app also exposes backend commands that can be used by a future `ccpets` CLI. Claude Code hooks call the app's hook command or a future CLI shim to update pet state.

## Pet Format

The MVP uses Petdex-compatible pet packages:

- `pet.json`
- `spritesheet.webp` or `spritesheet.png`

Pets are stored locally under:

`~/.ccpets/pets/<slug>`

The active pet and overlay settings are stored in:

`~/.ccpets/config.json`

Runtime state is stored in:

`~/.ccpets/state.json`

Events are appended to:

`~/.ccpets/events.jsonl`

## Scope

The MVP includes:

- Scan `~/.ccpets/pets`.
- Import a Petdex/Codex pet folder.
- Import pets from `~/.codex/pets`.
- Download pets from Petdex by slug or pasted Petdex install command.
- Select the active pet.
- Render a floating overlay window for the active pet.
- Map Claude Code events to pet states.
- Configure Claude Code settings/hooks.
- Show integration status and recent events in the manager.
- Support overlay options: show/hide, always-on-top, click-through setting, size, and saved position.

The MVP excludes:

- Injecting UI into Claude Code internals.
- Patching Claude Code application files.
- Account login or pet submission.
- Building a new remote registry.
- Full zip import.
- Pixel-perfect animation extraction for every unknown spritesheet layout.

## Claude Code Integration

CCPets uses Claude Code settings and hooks.

Hook events map to pet states:

- `SessionStart` -> `wake`
- `UserPromptSubmit` -> `listening`
- `PreToolUse` -> `working`
- `PostToolUse` -> `happy`
- `Stop` -> `idle`
- `Notification` -> `alert`
- error-like events -> `sad`

The manager can write or repair hooks in `~/.claude/settings.json`. Hooks should do minimal work and call CCPets with the event name. The hook handler records the event and updates `~/.ccpets/state.json`.

## Petdex Compatibility

CCPets can install from Petdex without requiring Node, npm, npx, or the `petdex` CLI.

Supported pasted command forms:

- `npx petdex install boba`
- `petdex install boba`
- `curl -sSf https://petdex.crafter.run/install/boba | sh`
- `irm https://petdex.crafter.run/install/boba?platform=ps1 | iex`

The app never executes pasted commands. It only parses a strict slug and downloads `pet.json` plus `spritesheet.webp/png` from the Petdex public manifest.

## Overlay Behavior

The overlay is a Tauri window:

- transparent
- decorationless
- always on top by default
- small and draggable when click-through is off
- hidden or shown from the manager

For the MVP, the overlay can display the spritesheet scaled down with a state label. Animation frame slicing can be added after the package format details are validated across real Petdex pets.

## Architecture

Project location:

`apps/ccpets-manager`

Rust backend modules:

- `paths.rs`: `~/.ccpets`, `~/.codex/pets`, and `~/.claude/settings.json` paths.
- `parser.rs`: Petdex command parsing and safe slug validation.
- `inventory.rs`: local pet scanning and Petdex package validation.
- `history.rs`: install/import/event history persistence.
- `manifest.rs`: Petdex manifest fetch and slug lookup.
- `installer.rs`: Petdex install, folder import, select active pet, safe uninstall.
- `claude.rs`: Claude Code settings/hook installation and doctor checks.
- `state.rs`: active state/config/event updates.
- `commands.rs`: Tauri command wrappers.

Frontend:

- Vite
- React
- TypeScript
- Tauri JavaScript API

Primary manager views:

- Pets
- Install
- Claude Code
- Overlay
- Events

## Error Handling

Expected user-facing errors:

- Unsupported Petdex command.
- Pet slug not found in Petdex manifest.
- Invalid local pet folder.
- Network failure fetching Petdex manifest or assets.
- Permission failure writing to `~/.ccpets`.
- Permission failure reading or writing `~/.claude/settings.json`.
- Overlay window unavailable.
- Hook installation blocked by malformed Claude settings JSON.

Errors should be specific and actionable without exposing stack traces.

## Testing

Backend tests should cover:

- Petdex command parsing.
- strict slug validation.
- local Petdex package detection.
- import path safety.
- config/state/event persistence.
- Claude Code settings hook patching.
- safe uninstall.

Frontend tests should cover:

- empty pets state.
- installed pet rows.
- active pet selection.
- install command disabled state.
- Claude integration status.
- overlay controls disabled states.

Manual verification should cover:

- manager app launch.
- overlay window creation.
- importing a local Petdex/Codex pet folder.
- installing a Petdex slug without Node/npx/petdex CLI.
- selecting the active pet.
- installing Claude Code hooks.
- simulating hook events and seeing overlay state update.
