# Petdex Manager Design

Date: 2026-05-04

## Goal

Build a lightweight cross-platform desktop manager for local Codex pets. The app should let a user inspect pets already installed under `~/.codex/pets`, paste an install command copied from the Petdex website, and install or reinstall pets without requiring Node, npm, npx, or the `petdex` CLI.

The manager complements the existing Petdex website and CLI. It does not replace the web gallery, account flows, submission flow, or remote search.

## Product Shape

Petdex Manager is a Tauri tray application built with a Vite React frontend and a Rust backend.

The app runs as a small desktop utility:

- It appears in the system tray or menu bar.
- Clicking the tray item opens the manager window.
- The first screen is the local installed pet inventory.
- A paste box accepts install commands copied from the Petdex website.

## Scope

The MVP includes:

- Scan `~/.codex/pets`.
- Display installed pet folders.
- Detect whether each pet is ready or broken.
- Show core pet metadata from `pet.json`.
- Open a pet folder in the system file manager.
- Copy a pet folder path.
- Uninstall a pet by safely deleting `~/.codex/pets/<slug>`.
- Parse an install command copied from Petdex.
- Download a pet directly from Petdex using the public manifest.
- Reinstall a known pet by downloading it again.
- Record install, reinstall, and uninstall events in `~/.petdex/downloads.json`.

The MVP excludes:

- Embedded remote gallery search.
- Account login.
- Pet submission.
- Zip import.
- Bulk repair or cleanup tools.
- Running pasted shell or PowerShell commands.
- Requiring the user to install Node, npm, npx, or `petdex`.

## Install Command Parsing

The app treats pasted commands as plain text and extracts a Petdex slug. It never executes the pasted text.

Supported command forms:

- `npx petdex install boba`
- `petdex install boba`
- `curl -sSf https://petdex.crafter.run/install/boba | sh`
- `irm https://petdex.crafter.run/install/boba?platform=ps1 | iex`

The parser accepts only strict slugs matching lowercase letters, numbers, and hyphens. If no slug can be parsed, the UI reports that the command is unsupported.

## Local Inventory

The backend scans `~/.codex/pets` and treats each child directory as a candidate pet.

For each candidate, it reads:

- `pet.json`
- `spritesheet.webp` or `spritesheet.png`

Status values:

- `Ready`: `pet.json` exists, parses as JSON, and a spritesheet exists.
- `Broken`: the folder exists but required files are missing or `pet.json` is invalid.

The UI displays:

- slug
- display name when available
- local path
- spritesheet type
- status
- selected metadata from `pet.json`

## Download Flow

When the user pastes a supported command and chooses Download:

1. The frontend sends the raw text to a Tauri command.
2. The backend parses the slug.
3. The backend fetches `https://petdex.crafter.run/api/manifest`.
4. The backend finds the matching manifest entry.
5. The backend creates `~/.codex/pets/<slug>`.
6. The backend downloads `pet.json`.
7. The backend downloads the spritesheet as `spritesheet.webp` or `spritesheet.png`.
8. The backend records the install event in `~/.petdex/downloads.json`.
9. The frontend refreshes the inventory.

If the manifest cannot be fetched, the local inventory still works. If the slug is not found, the UI tells the user to verify the command on the Petdex website.

## Reinstall Flow

Reinstall uses the same download flow, but starts from an installed pet slug. It overwrites `pet.json` and the downloaded spritesheet for that pet.

Reinstall is enabled when:

- the pet slug exists in the current Petdex manifest, or
- the download history has enough source information to resolve the pet by slug through the manifest.

## Uninstall Flow

Uninstall deletes exactly one local pet directory after confirmation.

Safety rules:

- The target must be inside `~/.codex/pets`.
- The target directory name must match the slug being uninstalled.
- The slug must pass the strict slug validation.
- The backend must not follow arbitrary user-provided paths for deletion.

After uninstall, the app records an uninstall event and refreshes the inventory.

## Download History

The manager stores its own state in:

`~/.petdex/downloads.json`

Each event records:

- slug
- displayName when known
- action: `install`, `reinstall`, or `uninstall`
- timestamp
- petDir
- source command when applicable
- Petdex site URL when known

History write failures do not block installation. The UI should surface a warning if the pet installed successfully but history could not be saved.

## Architecture

Project location:

`apps/petdex-manager`

Frontend:

- Vite
- React
- TypeScript
- Tauri JavaScript API

Backend:

- Tauri Rust commands
- filesystem scanning and safe deletion
- manifest fetching
- direct asset download
- download history persistence
- open folder integration

Core backend commands:

- `scan_installed_pets()`
- `install_from_command(command: String)`
- `reinstall_pet(slug: String)`
- `uninstall_pet(slug: String)`
- `read_download_history()`
- `open_pet_folder(slug: String)`
- `get_pet_path(slug: String)`, with clipboard writes handled by the frontend through the Tauri clipboard API

## UI Design

The MVP is a compact management panel rather than a marketing page.

Primary areas:

- Header with refresh and tray/window controls.
- Paste install command input with a Download action.
- Installed pet list.
- Detail pane for the selected pet.
- Downloads history tab.

The UI should be dense, predictable, and suitable for repeated local management. It should not embed a remote gallery. For finding pets, the UI can link to the Petdex website.

## Error Handling

Expected user-facing errors:

- Unsupported install command.
- Pet slug not found in Petdex manifest.
- Network failure while fetching the manifest or assets.
- Permission failure writing to `~/.codex/pets`.
- Permission failure writing to `~/.petdex/downloads.json`.
- Broken local pet due to missing files or invalid `pet.json`.
- Uninstall blocked by safety checks.

Errors should be specific enough to explain the next action without exposing internal stack traces.

## Testing

Backend tests should cover:

- install command parsing for supported forms
- rejection of unsafe slugs and unsupported commands
- local inventory classification
- safe uninstall path validation
- history read/write behavior

Frontend tests should cover:

- empty local inventory state
- ready and broken pet rows
- paste command validation feedback
- action disabled states

Manual verification should cover:

- launching the Tauri app
- tray/menu behavior
- scanning a temporary pets directory
- installing from a copied website command
- uninstall confirmation and deletion
- operation without Node, npm, npx, or `petdex` installed
