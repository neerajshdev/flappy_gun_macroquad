# FlappyGun - Game Design Document (GDD)

## 1. Executive Summary & Core Hook
- **Title**: FlappyGun
- **Genre**: Hyper-Casual Arcade Physics Runner / Skill Action
- **Elevator Pitch**: *You don't tap to flap — you tap to shoot, and every gunshot's recoil propels you.*
- **Platform Targets**: Mobile First (Android portrait 480x800, 60–120 FPS target), Desktop (Linux, macOS, Windows).
- **Session Length**: Fast, high-adrenaline 30–90 second runs with an instant restart loop.
- **Tech Stack**: Rust 2024, Macroquad 0.4+, `minreq` + `rustls`, Android NDK via Gradle.

---

## 2. Mood, Theme & Audio-Visual Aesthetics ("Game Juice")

### 2.1 Mood & Tone
- **Punchy & Kinetic**: Every shot feels like lighting a firecracker. High kinetic impact, physical weight, snappy response.
- **Cartoony Badassery**: Stylized comic-book neon arcade action. Playful and explosive, never gritty or military-serious.
- **Humorous Friction**: Tumbling out of control, barely squeezing through tight pipes while shooting backward to slow down or forward to accelerate.

### 2.2 Visual Style & Color Palette
- **Art Style**: Clean, high-contrast 2D flat-vector styling with crisp outlines.
- **Color Palette**:
  - Sky: Deep twilight gradients (`#0B0E14` to `#1B2433`)
  - City Skyline: Dark silhouette layer with parallax scrolling
  - Pipes / Metal: Cyber Industrial (`#222B38`, `#38465C`) with warning neon stripes
  - Targets & Bullets: High-visibility electric amber/gold (`#FFB800`, `#FF7A00`) and hot magenta/cyan accents

### 2.3 Juice-First Design Checklist
- **Muzzle Flash**: 1-frame explosive flare + smoke puff.
- **Squash & Stretch**: Gun scales horizontally on fire (`vec2(0.55, 0.32)`), snapping back with elastic ease.
- **Shell Ejection**: Brass shell casing flung with random angular spin and gravity bounce.
- **Camera Shake**: Decay-based camera trauma proportional to caliber and explosions (`trauma^2` formula).
- **Hitstop (Micro Freeze-frame)**: 0.04s time-scale pause on destroying targets or near-miss scrapes.
- **Screen Flash**: 1-frame translucent white/amber overlay on critical events and revives.
- **Revive Shield & Flicker**: 1.8-second golden pulse / opacity flicker during post-revive invulnerability.

### 2.4 Audio Design
- **Shooting**: Bass-heavy, satisfying mechanical crack + spring rattle.
- **Die**: Impact crunch on pipe collision.
- **Hit**: Crisp glass/metal shatter on target destruction.
- **Score Chime**: Crisp reward bell on successfully navigating pipes.
- **Revive Stinger**: Energetic upward power-up chord when resuming run.
- **BGM**: Looping background soundtrack with dynamic volume ducking on defeat (0.50 -> 0.18), restored on revive.

---

## 3. Core Mechanics & Physics Specification

### 3.1 Dual-Action Recoil Vector (Propulsion & Offense)
- Tap anywhere on screen = Gun fires a bullet from its muzzle marker.
- **Newtonian Kickback**:
  $$\vec{V}_{\text{recoil}} = -\vec{D}_{\text{barrel}} \times F_{\text{recoil}}$$
  - Barrel pointing **down** $\rightarrow$ Player flies **upward**.
  - Barrel pointing **forward** $\rightarrow$ Player slows down / brakes backward.
  - Barrel pointing **backward** $\rightarrow$ Player propels forward with turbo speed.
- **Tumbling Torque (The Rotational Dilemma)**:
  - Each gunshot imparts an angular impulse ($\omega_{\text{kick}}$), making the gun tumble in the air.
  - The player cannot simply spam fire: firing rhythm determines barrel direction. Timing shots when the barrel sweeps downward is required to maintain altitude.

### 3.2 Obstacles & World Progression
1. **Classic Flappy Pipes (Static Hazard)**: Top and bottom pipes with clearance gaps. Fatal on contact.
2. **Destructible Targets / Crates**:
   - Suspended inside pipe gaps or blocking the lane.
   - Bullets damage and destroy them, turning fatal collisions into point bonuses and clearing paths.
3. **Coins & Pickups**: Floating collectibles rewarding risky proximity near obstacles.
4. **Dynamic Scrolling**:
   - Screen scrolls infinitely forward along the X-axis.
   - Parallax layers: Fast foreground ground, medium silhouette city skyline, slow stars/sky.

### 3.3 State Machine Architecture & Game States

```mermaid
stateDiagram-v2
    [*] --> Ready: App Boot & Initialization

    state Ready {
        [*] --> IdleReady
        IdleReady: Hovering gently at spawn (X=160, Y=400)
        IdleReady: revives_used = 0, score = 0
    }

    state Flying {
        [*] --> NormalFlight

        state NormalFlight {
            FlightMotion: Active tumbling & recoil propulsion
            FlightCollision: Pipe and target collisions active
        }

        state Invulnerable {
            ShieldActive: Position restored to death_pos
            ShieldActive: Soft upward hover drift (V = (0, -80))
            ShieldActive: 1.8s hazard collision immunity
            ShieldActive: Golden shield pulse & sprite flicker
        }

        Invulnerable --> NormalFlight: Invulnerability timer expires (1.8s)
    }

    state Dead {
        [*] --> EvaluateReviveStatus
        EvaluateReviveStatus --> ReviveEligible: revives_used < 2
        EvaluateReviveStatus --> RunOver: revives_used == 2

        state ReviveEligible {
            RevivePrompt: Shows REVIVE (X LEFT) + RESTART + LEADERBOARD
            RevivePrompt: Score submission deferred
        }

        state RunOver {
            FinalPrompt: Shows RESTART + LEADERBOARD
            FinalPrompt: Final score automatically submitted to API
        }
    }

    state LeaderboardModal {
        ModalOverlay: Dark backdrop overlay
        ModalOverlay: Global Top 5 & Player Rank
    }

    %% Transitions
    Ready --> Flying: Tap Screen (Fires first bullet & launches)
    NormalFlight --> Dead: Hazard Collision (Records death_pos)

    ReviveEligible --> Invulnerable: Tap REVIVE (revives_used += 1, score retained)
    ReviveEligible --> Ready: Tap RESTART (Forfeits revives, resets run)
    RunOver --> Ready: Tap RESTART (Resets score & revives)

    Ready --> LeaderboardModal: Tap LEADERBOARD
    Dead --> LeaderboardModal: Tap LEADERBOARD
    LeaderboardModal --> Ready: Close / Back (Return to Ready)
    LeaderboardModal --> Dead: Close / Back (Return to Dead)
```

#### Detailed State Definitions

| State | Scope & Lifecycle | Physics & Entity Behavior | Collision Detection | Camera Behavior | UI & Overlay Controls |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`Ready`** | Initial pre-run idle state; also entered on `RESTART`. | Gun hovers with gentle vertical oscillation at fixed spawn $(160, 400)$. Barrel points forward. | Disabled. | Static, locked at world origin $(240, 400)$. | Title banner ("FLAPPY GUN"), animated "TAP TO SHOOT" prompt, and "LEADERBOARD" button. |
| **`Flying (NormalFlight)`** | Active gameplay run in progress. | Newtonian kickback propels gun on tap ($\vec{V}_{\text{recoil}}$); tumbling torque ($\omega_{\text{kick}}$); gravity applies continuously. | Fully active against pipes, boundaries, targets, and coins. | Dynamically tracks gun with forward lead ($+80\text{px}$) and vertical lerp dampening. | Minimal in-game HUD: Large drop-shadowed score counter. |
| **`Flying (Invulnerable)`** | Post-revive recovery sub-state ($t \le 1.8\text{s}$). | Gun respawns at `death_pos` with buoyant upward impulse ($\vec{V} = (0, -80)$); horizontal orientation. | **Immune to fatal hazard collisions.** Overlapping pipes cleared. | Camera instantly recenters on `death_pos` without disorienting cuts. | HUD score retained; gun renders with golden shield pulse & 16 Hz opacity flicker. |
| **`Dead (ReviveEligible)`** | Player collided with hazard, but `revives_used < 2`. | Gun tumbles downward with defeat impulse. Hitstop triggers (0.04s); BGM ducks to 0.18. | Disabled. | Static at point of death; screenshake trauma decays. | "GAME OVER" panel with current score, best score, primary **`REVIVE (X LEFT)`** button, **`RESTART`**, and **`LEADERBOARD`**. |
| **`Dead (RunOver)`** | Player collided with hazard and has exhausted revives (`revives_used == 2`). | Gun tumbles downward into ground. Run officially finishes; best score submitted to API. | Disabled. | Static at point of death. | "GAME OVER" panel with current score, best score, **`RESTART`**, and **`LEADERBOARD`** (`REVIVE` button hidden). |
| **`LeaderboardModal`** | Modal overlay accessed from either `Ready` or `Dead`. | Base game simulation remains suspended behind darkened dimmer. | Disabled. | Preserves underlying camera state. | Fullscreen modal card displaying Global Top 5 badges (🥇🥈🥉4. 5.), player rank highlight, `REFRESH`, and `BACK`. |

### 3.4 Revive System Specification (Max 2 Revives Per Run)
- **Allowance**: Each continuous run permits a maximum of **2 revives** (`revives_used < 2`).
- **Resumes From Death Position**:
  - The gun respawns at the exact $X$ position where collision occurred.
  - The vertical position $Y$ is clamped into safe flying bounds ($[120.0, 580.0]$) to prevent spawning directly inside ceiling or ground boundaries.
  - Velocity is zeroed out with a slight upward hover impulse (`vec2(0.0, -80.0)`), allowing the player a split-second to orient before falling.
- **Invulnerability Period**:
  - Grants **1.8 seconds of invulnerability** upon revival.
  - Pipe/hazard collision checks are skipped during invulnerability.
  - The gun renders with a pulsing golden shield effect / sprite flicker.
- **Hazard Clearing**:
  - Any obstacle pipe immediately overlapping the respawn location is marked as cleared/passed so the player has an unobstructed recovery corridor.
- **Score Retention**:
  - The current run score is preserved and continues accumulating.
- **Run Finalization & Leaderboard**:
  - Leaderboard score submission occurs when the run officially terminates (either when the player is out of revives, or chooses to tap "RESTART").
- **UI Presentation**:
  - If revives remain, the Game Over screen features a primary **REVIVE (X LEFT)** button above RESTART.
  - If no revives remain (`revives_used >= 2`), the REVIVE button is disabled or hidden.
  - Starting a new game via "RESTART" resets `revives_used` back to 0.

---

## 4. Challenge Curve & Difficulty Balancing

| Phase | Distance / Score | Spacing | Obstacles | Player Rhythm Challenge |
| :--- | :--- | :--- | :--- | :--- |
| **Intro** | 0 – 5 | Wide gaps ($260\text{px}$) | Plain pipes only | Learning the tumble-and-kick timing |
| **Early** | 6 – 15 | Standard ($220\text{px}$) | Destructible targets appear | Timing shots to both climb and hit targets |
| **Mid** | 16 – 35 | Narrow ($190\text{px}$) | Moving pipes + targets | Managing forward speed vs. panic spamming |
| **Flow** | 36+ | Dynamic | Multi-layered hazards + coin trails | Peak twitch-mastery, high risk-reward |

---

## 5. Backend & Online Leaderboard System

Detailed specification: [`.agents/features/leaderboard.md`](file:///mnt/disk/Projects/rust/flappy_gun_macroquad/.agents/features/leaderboard.md)

### 5.1 Architecture & Endpoints
- **Base URL**: `https://mf03983wp0pxdias0zi0clxk.sin.prisma.build`
- **Guest Authentication**: `POST /auth/guest` exchanging persistent device ID for JWT token.
- **Score Submission**: `POST /scores` with `Authorization: Bearer <token>` upon final run termination.
- **Global Top 5**: `GET /leaderboard?limit=5` returning top ranked scores.
- **Personal Rank**: `GET /leaderboard/me` returning current player's rank and best score.

### 5.2 Client Architecture
- Implemented in `src/leaderboard.rs` with non-blocking worker channels.
- Persists authentication in `lb_auth.json` and cached top 5 in `lb_cache.json`.
- Displays top 5 medals (🥇 1st Gold, 🥈 2nd Silver, 🥉 3rd Bronze, 4., 5.) with player highlight and personal best rank footer.

---

## 6. Full-Screen Display & Viewport Scaling (Zero Letterboxing)

### 6.1 Dynamic Viewport Expansion Formula
- **Base Canvas**: 480 × 800 portrait design units.
- **Dynamic Expansion**: On smartphones with aspect ratios taller than 3:5 (e.g. 16:9, 18:9, 19.5:9, 20:9), the virtual width remains fixed at 480 units while the virtual height expands dynamically:
  $$\text{scale} = \frac{\text{screen\_width}}{480.0}$$
  $$\text{virtual\_height} = \frac{\text{screen\_height}}{\text{scale}} = 480.0 \times \frac{\text{screen\_height}}{\text{screen\_width}}$$
- **Aspect Ratio Integrity**: Scale is uniform across both axes, preserving 1:1 pixel aspect ratio without stretching or distortion.

### 6.2 Visual & UI Anchoring Architecture
- **Sky**: Stretched to cover the dynamic `[virtual_width, virtual_height]` camera bounds.
- **Ground**: Grass line anchored at $y = 690.0$; dirt extends dynamically downward past the lowest visible camera boundary.
- **Pipes**: Drawn with 900px vertical sprite height to guarantee no visible clipping off-screen.
- **UI & Modals**:
  - HUD Score anchored to top safe margin.
  - Ready Screen, Game Over panel, and Leaderboard dialog centered at $\text{virtual\_height} \times 0.5$.
- **Android Immersive Fullscreen**:
  - Immersive sticky full-screen mode active in `MainActivity.java` with display cutout support.
  - `ResizingLayout.java` GL surface view padding removed for system bars.
