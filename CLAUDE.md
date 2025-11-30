# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Proser is a Tauri-based desktop application with a CodeMirror editor for prose writing. The app features a minimalist text editor with focus mode (dims non-active lines) and line wrapping.


Uses `mise` for Node.js and pnpm version management (mise.toml)

## Architecture

**Frontend (TypeScript/Vite)**
- `src/main.ts`: CodeMirror editor setup with custom styling (dracula theme, focus mode)
- `index.html`: Minimal HTML structure with single editor div
- Uses CodeMirror 6 with line wrapping and minimal setup

**Backend (Rust/Tauri)**
- `src-tauri/src/lib.rs`: Main Tauri application setup and command handlers
- `src-tauri/src/main.rs`: Entry point that calls `proser_lib::run()`
- Tauri 2.x with plugin-opener

**Build Configuration**
- Frontend built with Vite (TypeScript compilation + bundling)
- Tauri config at `src-tauri/tauri.conf.json` specifies dev/build commands
- Dev server runs on port 1420

## Development Commands

**Install dependencies:**
```bash
pnpm install
```

**Development mode (frontend only):**
```bash
pnpm dev
```

**Development mode (full Tauri app):**
```bash
pnpm tauri dev
```

**Build:**
```bash
pnpm build              # Build frontend
pnpm tauri build        # Build full Tauri app
```

**TypeScript compilation only:**
```bash
pnpm exec tsc --noEmit
```

**Cargo commands (from src-tauri/):**
```bash
cd src-tauri
cargo build             # Build Rust backend
cargo test              # Run Rust tests
cargo clippy            # Lint Rust code
```

## Key Design Patterns

- **Focus Mode**: `dimOtherLines` theme sets non-active lines to 0.2 opacity in src/main.ts:9-13
- **Tauri Commands**: Rust functions marked with `#[tauri::command]` can be invoked from frontend via `invoke()`
- **Library Structure**: Rust backend uses lib/bin split (`proser_lib` crate) for Tauri compatibility
- **Package Manager**: Project uses pnpm (see `pnpm-lock.yaml` and `pnpm-workspace.yaml`)
