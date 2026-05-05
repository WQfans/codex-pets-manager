# CCPets Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build CCPets as a Tauri desktop manager plus floating overlay for Claude Code, with Petdex-compatible pet install/import support.

**Architecture:** Reuse the existing Tauri/Vite scaffold as `apps/ccpets-manager`. Rust owns filesystem, Petdex download/import, Claude settings patching, config/state/events, and overlay window commands. React owns manager UI, overlay UI routing, and clipboard/display interactions.

**Tech Stack:** Tauri 2, Rust, Vite, React, TypeScript, Vitest, CSS.

---

## Tasks

- [ ] Rename Petdex Manager scaffold to CCPets and update package/Tauri identifiers.
- [ ] Implement Rust core modules for paths, parser, inventory, history, manifest, installer/importer, Claude settings, state, and commands.
- [ ] Add Tauri overlay window creation and manager commands.
- [ ] Build React manager UI for pets, install/import, Claude integration, overlay controls, and events.
- [ ] Build React overlay UI that renders the active pet/state.
- [ ] Verify with `npm test`, `npm run check`, `npm --workspace apps/ccpets-manager run build`, and `cargo test --manifest-path apps/ccpets-manager/src-tauri/Cargo.toml`.
- [ ] Commit and push to `main`.
