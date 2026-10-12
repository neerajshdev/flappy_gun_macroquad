# FlappyGun - Project Specification (SDD)
**Version:** 1.0 | **Status:** Active | **Platform:** Android & Desktop (Rust + Macroquad)

## Index
1. [Executive Summary & Core Hook](#1-executive-summary--core-hook)
2. [Specification Map & Document Index](#2-specification-map--document-index)
3. [High-Level System Architecture](#3-high-level-system-architecture)
4. [Master Game Loop & Run Lifecycle Flow](#4-master-game-loop--run-lifecycle-flow)
5. [Key Design Constraints & Principles](#5-key-design-constraints--principles)

---

## 1. Executive Summary & Core Hook
- **Title**: FlappyGun
- **Genre**: Hyper-Casual Arcade Physics Runner / Skill Action
- **Elevator Pitch**: *You don't tap to flap — you tap to shoot, and every gunshot's recoil propels you.*
- **Platform Targets**:
  - **Mobile First**: Android portrait (`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`), 60–120 FPS target.
  - **Desktop**: Linux, macOS, Windows.
- **Session Length**: Fast, high-adrenaline 30–90 second runs with an instant restart loop.
- **Technology Stack**:
  - **Engine**: [Macroquad](https://macroquad.rs/) 0.4+ (Pure Rust 2D engine on miniquad).
  - **Language**: Rust 2024 Edition (100% statically typed, zero unsafe in gameplay).
  - **Networking**: `minreq` + `rustls` + `webpki-roots` (Zero external C/OpenSSL dependencies).
  - **Monetization**: Provider-agnostic rewarded video ads (`AdProvider` layer + Android JNI bridge).
  - **Backend**: Deployed Elysia.js / Prisma REST service (`https://mf03983wp0pxdias0zi0clxk.sin.prisma.build`).

---

## 2. Specification Map & Document Index

To eliminate content scattering and redundancy, all project specifications are consolidated into cohesive domain documents within `./specs/`:

| Document | Scope & Contents |
| :--- | :--- |
| [**`specs/game_design.md`**](./game_design.md) | **Core Gameplay, Physics, Juice & Viewport**: Newtonian kickback formulas, tumbling torque, obstacle types, challenge progression curve, game states, camera tracking, dynamic viewport expansion, and audiovisual juice. |
| [**`specs/monetization_revive.md`**](./monetization_revive.md) | **Monetization & Revive System**: Rewarded-ad gated revives (max 2 per run), respawn spatial rules, 1.8s invulnerability shield, no-fill fallback, reward verification, UI layout, and GDPR/CCPA privacy compliance. |
| [**`specs/systems_architecture.md`**](./systems_architecture.md) | **Systems, Networking & Architecture**: Non-blocking worker threads, Leaderboard REST client, offline persistence (`lb_auth.json`, `lb_cache.json`), `AdProvider` bridge, and data models. |
| [**`specs/standards_workflow.md`**](./standards_workflow.md) | **Coding Standards & SDD Workflow**: Safe Rust rules, module layout, file headers, viewport discipline, "why" logic comments, pre-implementation checklist, and multi-ABI build verification. |

---

## 3. High-Level System Architecture

```mermaid
flowchart TD
    subgraph Engine ["Macroquad Engine & OS Layer"]
        OS["Android / Desktop Window"] --> Loop["Main Frame Loop (lib.rs)"]
        Touch["Touch / Mouse Input"] --> VP["Virtual Viewport (480x800)"]
    end

    subgraph GameLoop ["Game Orchestrator (src/game.rs)"]
        VP --> GM["Game State Machine"]
        GM --> GunEnt["Gun Physics Entity (src/gun.rs)"]
        GM --> ObsEnt["Obstacles & Targets (src/obstacles.rs)"]
        GM --> JuiceSys["Juice & Screen Shake (src/juice.rs)"]
        GM --> PartSys["Particles & Bullets (src/particles.rs)"]
        GM --> UISys["HUD & Modals (src/ui.rs)"]
    end

    subgraph AsyncWorkers ["Non-Blocking Worker Channels (mpsc)"]
        GM -- "WorkerCmd" --> LBWorker["Leaderboard Worker (src/leaderboard.rs)"]
        LBWorker -- "WorkerResp" --> GM
        
        GM -- "AdCmd" --> AdLayer["Ad Provider Layer (src/ads.rs)"]
        AdLayer -- "AdEvent" --> GM
    end

    subgraph ExternalServices ["External Boundaries"]
        LBWorker <--> REST["Elysia REST API (HTTPS)"]
        AdLayer <--> JNIBridge["Android JNI SDK Bridge / Desktop Stub"]
        LBWorker <--> Disk["Local Cache (lb_auth.json, lb_cache.json)"]
    end
```

---

## 4. Master Game Loop & Run Lifecycle Flow

```mermaid
sequenceDiagram
    participant Player as Player
    participant Game as Game Loop (Main Thread)
    participant Ad as Ad Worker (src/ads.rs)
    participant API as Leaderboard Worker (src/leaderboard.rs)

    Player->>Game: Launch App
    Game->>API: Authenticate Guest & Fetch Top 5 (lb_auth.json / HTTPS)
    Game-->>Player: Display Ready Screen ("TAP TO SHOOT")

    Player->>Game: Tap Screen (Shoot)
    Game-->>Player: Launch Gun into NormalFlight

    loop Active Gameplay Run
        Player->>Game: Tap (Newtonian kickback impulse & bullet fire)
        Game->>Game: Update tumble torque, pipe scrolling, collision checks
    end

    alt Hazard Collision (revives_used < 2)
        Game->>Ad: Prefetch Rewarded Ad
        Game-->>Player: Display Game Over with "▶ REVIVE (X LEFT)"
        alt Player Taps Revive
            Player->>Game: Tap "▶ REVIVE"
            Game->>Ad: ShowRewarded
            Ad-->>Game: RewardEarned Callback
            Game-->>Player: Respawn at death_pos + 1.8s Invulnerability Shield
        else Player Taps Restart
            Player->>Game: Tap "RESTART"
            Game->>API: Submit Score (POST /scores)
            Game-->>Player: Reset to Ready Screen
        end
    else Hazard Collision (revives_used == 2)
        Game->>API: Submit Score (POST /scores)
        Game-->>Player: Display Game Over ("RESTART" & "LEADERBOARD")
    end
```

---

## 5. Key Design Constraints & Principles
1. **Simplicity First**: Clean, idiomatic Rust. Zero unnecessary meta-programming.
2. **Zero Unhandled Panics**: The game must never crash on audio missing, network drop, or ad failure.
3. **Strict Non-Blocking Execution**: Main loop runs 60–120 FPS; all network, file I/O, and ad SDK interactions occur via asynchronous worker threads.
4. **Player-First Monetization**: Rewarded video ads only. No banners, no interstitials, no mid-run gameplay interruptions.
5. **Deterministic Viewport**: Fixed canonical $480 \times 800$ design units with dynamic vertical expansion for ultra-tall mobile screens (zero letterboxing).
