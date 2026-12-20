# AGENTS.md - FlappyGun (Rust + Macroquad) AI Assistant Guide

Welcome to the **FlappyGun** repository. This file serves as the top-level index and orchestrator for AI coding assistants (Antigravity, Gemini, Copilot, Cursor, etc.).

All detailed specifications, design documents, and coding rules are modularized inside the standard `specs/` directory.

---

## 1. Project At A Glance
- **Game**: FlappyGun (Arcade Physics Runner / Hyper-Casual Skill Game)
- **Core Hook**: *You don't tap to flap — you tap to shoot.* Recoil physics propels a tumbling firearm through obstacles.
- **Engine / Framework**: [Macroquad](https://macroquad.rs/) 0.4+ (Pure Rust 2D game engine on top of miniquad)
- **Target Platforms**: Mobile First (Android arm64-v8a, armeabi-v7a, x86_64, x86), Desktop (Linux, macOS, Windows)
- **Target Resolution**: $480 \times 800$ portrait virtual viewport (Fixed aspect ratio, letterboxed, 60–120 FPS)
- **Primary Language**: Rust 2024 Edition (100% statically typed, zero unsafe in game logic)
- **Networking**: `minreq` + `rustls` (Pure Rust HTTPS client with webpki-roots, zero external C/OpenSSL dependencies)

---

## 2. Mandatory Modular Specifications
All agents working on this codebase must read and adhere to the specialized documents in `specs/`:

| Document | Purpose & Responsibilities |
| :--- | :--- |
| [**`specs/index.md`**](file:///mnt/disk/Projects/rust/flappy_gun_macroquad/specs/index.md) | **Master SDD Index**: Executive summary, system architecture diagram, master sequence flow, and design constraints. |
| [**`specs/game_design.md`**](file:///mnt/disk/Projects/rust/flappy_gun_macroquad/specs/game_design.md) | **Game Design Document**: Core mechanics, recoil physics formulas, obstacle types, difficulty balancing, state machine, viewport expansion, and audiovisual juice. |
| [**`specs/monetization_revive.md`**](file:///mnt/disk/Projects/rust/flappy_gun_macroquad/specs/monetization_revive.md) | **Monetization & Revive Specification**: Rewarded-ad gated revives (max 2 per run), respawn rules, 1.8s invulnerability shield, no-fill fallback, and GDPR/CCPA privacy compliance. |
| [**`specs/systems_architecture.md`**](file:///mnt/disk/Projects/rust/flappy_gun_macroquad/specs/systems_architecture.md) | **Systems, Networking & Architecture**: Non-blocking worker threads, Leaderboard REST client, offline persistence (`lb_auth.json`, `lb_cache.json`), `AdProvider` bridge, and data models. |
| [**`specs/standards_workflow.md`**](file:///mnt/disk/Projects/rust/flappy_gun_macroquad/specs/standards_workflow.md) | **Coding Standards & SDD Workflow**: Safe Rust rules, module layout, file headers, viewport discipline, pre-implementation checklist, and multi-ABI build verification. |

---

## 3. The Prime Directive: Design-First Before Implementation

Whenever an agent is tasked with:
- Introducing a new game mechanic or feature
- Updating game balancing, difficulty curves, or physics
- Redesigning UI, juice systems, audio, or game modes

The agent **MUST NOT** jump straight to coding Rust files or modifying the build setup. Instead, the agent must:
1. **Document the Design First**: Create or update the game design specification in `specs/game_design.md` (or the relevant specification in `specs/`).
2. **Detail the Full Scope**: Define player feel, mood/tone, recoil interaction, math/formulas, audiovisual juice, and balancing.
3. **Implement Strictly Against the Spec**: The code and scene architecture must match the documented specification.

---

## 4. Quick Architecture Overview

Following Flutter-style directory hierarchy where `Cargo.toml` resides at the workspace root:

```
flappy_gun_macroquad/
├── Cargo.toml            # Rust crate manifest (minreq, serde, macroquad)
├── src/                  # Pure Rust game modules
│   ├── lib.rs            # Entrypoint (quad_main, window_conf, input routing, main loop)
│   ├── game.rs           # Game orchestrator (state machine, camera tracking, update & draw)
│   ├── gun.rs            # Player firearm entity (tumble physics, recoil impulses, states)
│   ├── obstacles.rs      # Procedural pipe pairs and destructible targets
│   ├── particles.rs      # Bullets, brass casings, smoke, spark bursts, floating text
│   ├── juice.rs          # Screenshake trauma decay, hitstop micro-freeze, screen flash
│   ├── ui.rs             # Virtual viewport scaling (480x800), HUD, menus, leaderboard modal
│   ├── leaderboard.rs    # Asynchronous worker thread, REST API client, offline cache
│   ├── platform.rs       # OS platform bridge (opens privacy policy URL in system browser)
│   └── assets.rs         # Embedded textures and sound effects (include_bytes!)
├── assets/               # Embedded game assets
│   ├── sprites/          # Gun, pipes, bullets, casings, city skyline, sky, smoke, coin
│   └── audio/            # Shoot, die, hit, score, click, and background music
└── android/              # Android Gradle Project
    ├── app/              # Application module (MainActivity, QuadSurface, ResizingLayout)
    └── build.gradle      # Rust Gradle plugin configuration compiling for all 4 Android ABIs
```

### Key Architectural Patterns
- **Virtual Viewport Projection**: Rendering runs on a canonical $480 \times 800$ virtual canvas. `Viewport::compute()` manages black letterbox bars and converts physical touch/mouse screen coordinates via `viewport.to_virtual()`.
- **World Pass vs UI Pass**:
  - `viewport.set_world_camera()`: World-space rendering (gun, obstacles, particles, parallax) followed smoothly by camera with screen-shake offsets.
  - `viewport.set_ui_camera()`: Screen-space rendering (HUD, title screen, game over, leaderboard modal).
- **Non-Blocking Worker Channels**: The game loop runs on the main thread. Network calls and heavy I/O **must never block** the render loop. Asynchronous jobs run on worker threads using `std::sync::mpsc` channels (`WorkerCmd`, `WorkerResp`).

---

## 5. Development & Verification Commands

| Action | Command |
| :--- | :--- |
| **Typecheck & Validate** | `cargo check` |
| **Desktop Build** | `cargo build` |
| **Desktop Run** | `cargo run` |
| **Android Debug APK** | `cd android && ./gradlew assembleDebug` |
| **Android Release AAB** | `cd android && ./gradlew bundleRelease` |
| **Clean Build Artifacts** | `cargo clean && cd android && ./gradlew clean` |
