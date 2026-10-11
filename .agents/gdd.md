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
- **Screen Flash**: 1-frame translucent white/amber overlay on critical events.

### 2.4 Audio Design
- **Shooting**: Bass-heavy, satisfying mechanical crack + spring rattle.
- **Die**: Impact crunch on pipe collision.
- **Hit**: Crisp glass/metal shatter on target destruction.
- **Score Chime**: Crisp reward bell on successfully navigating pipes.
- **BGM**: Looping background soundtrack with dynamic volume ducking on defeat (0.50 -> 0.18).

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

### 3.3 State Machine Architecture
```
    [ READY / TITLE ]  -- (First Tap) -->  [ FLYING ]
                                                |
                                           (Collision)
                                                v
    [ READY / REPLAY ] <-- (Instant Tap) - [ GAME OVER ]
```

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
- **Score Submission**: `POST /scores` with `Authorization: Bearer <token>` upon game over.
- **Global Top 5**: `GET /leaderboard?limit=5` returning top ranked scores.
- **Personal Rank**: `GET /leaderboard/me` returning current player's rank and best score.

### 5.2 Client Architecture
- Implemented in `src/leaderboard.rs` with non-blocking worker channels.
- Persists authentication in `lb_auth.json` and cached top 5 in `lb_cache.json`.
- Displays top 5 medals (🥇 1st Gold, 🥈 2nd Silver, 🥉 3rd Bronze, 4., 5.) with player highlight and personal best rank footer.
