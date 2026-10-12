# Game Design Specification: Core Gameplay, Physics, Juice & Viewport

**Part of:** [FlappyGun Specification Driven Development (SDD)](./index.md)

---

## 1. Core Mechanics & Newtonian Physics

### 1.1 Dual-Action Recoil Vector (Propulsion & Offense)
- **Input Action**: Tapping anywhere on the screen fires a projectile from the muzzle marker.
- **Newtonian Kickback Formula**:
  $$\vec{V}_{\text{recoil}} = -\vec{D}_{\text{barrel}} \times F_{\text{recoil}}$$
  - **Barrel pointing Down**: Player propels **upward** (combating gravity).
  - **Barrel pointing Forward**: Player **decelerates / brakes backward**.
  - **Barrel pointing Backward**: Player gains **turbo forward propulsion**.

### 1.2 Tumbling Torque (The Rotational Dilemma)
- Each gunshot imparts an angular rotational impulse ($\omega_{\text{kick}}$), inducing air tumbling.
- **Timing Over Spamming**: Rapid uncontrolled tapping causes erratic tumbling. Players must master rhythm, firing specifically as the barrel rotates downward to maintain stable flight altitude.

---

## 2. World Entities & Obstacle Progression

### 2.1 Obstacle Types
1. **Classic Flappy Pipes (Static Hazard)**: Top and bottom vertical pipe pairs with gap clearance. Fatal on contact.
2. **Destructible Targets / Crates**:
   - Suspended inside pipe gaps or blocking lanes.
   - Bullets damage and break them, converting fatal hazards into bonus score and open flight paths.
3. **Coins & Pickups**: Floating bonus collectibles incentivizing high-risk proximity flight.

### 2.2 Dynamic Scrolling & Parallax
- The world continuously scrolls along the $+X$ axis.
- **Parallax Layers**:
  - **Foreground**: Fast ground with grass line at $y = 690.0$.
  - **Midground**: Dark silhouette city skyline scrolling at 0.35x world speed.
  - **Background**: Deep twilight sky gradient with slow star drift.

---

## 3. Challenge Curve & Difficulty Balancing

| Phase | Score / Distance | Pipe Gap | Obstacle Types | Player Challenge |
| :--- | :--- | :--- | :--- | :--- |
| **Intro** | 0 – 5 | Wide ($260\text{px}$) | Static plain pipes only | Mastering gun recoil timing and flip rhythm |
| **Early** | 6 – 15 | Standard ($220\text{px}$) | Destructible targets appear | Aligning shots to both climb and destroy targets |
| **Mid** | 16 – 35 | Narrow ($190\text{px}$) | Moving pipes + targets | Managing horizontal drift speed vs. panic spam |
| **Flow** | 36+ | Dynamic ($175–190\text{px}$) | Multi-layer hazard clusters + coins | High-speed twitch mastery and risk-reward optimization |

---

## 4. Game State Machine

```mermaid
stateDiagram-v2
    [*] --> Ready: App Boot / Restart

    state Ready {
        HoverIdle: Gun hovers gently at spawn (X=160, Y=400)
        HoverIdle: revives_used = 0, score = 0
    }

    state Flying {
        [*] --> NormalFlight

        state NormalFlight {
            NormalFlightMotion: Active tumbling & recoil propulsion
            NormalFlightColl: Hazard collisions active
        }

        state Invulnerable {
            ShieldMotion: Respawn at death_pos with upward drift
            ShieldMotion: 1.8s hazard collision immunity
            ShieldMotion: Golden shield pulse & 16Hz sprite flicker
        }

        Invulnerable --> NormalFlight: Invulnerability expires (1.8s)
    }

    state Dead {
        [*] --> EvaluateReviveStatus
        EvaluateReviveStatus --> ReviveEligible: revives_used < 2
        EvaluateReviveStatus --> RunOver: revives_used == 2

        state ReviveEligible {
            PromptRevive: Shows REVIVE (X LEFT) + RESTART + LEADERBOARD
            PromptRevive: Online score submission deferred
        }

        state RunOver {
            PromptRunOver: Shows RESTART + LEADERBOARD
            PromptRunOver: Best score submitted to API
        }
    }

    state LeaderboardModal {
        ModalOverlay: Dark backdrop overlay
        ModalOverlay: Global Top 5 & Player Rank
    }

    %% Transitions
    Ready --> Flying: Tap Screen (First shot launches run)
    NormalFlight --> Dead: Hazard Collision (Record death_pos)

    ReviveEligible --> Invulnerable: Rewarded Ad Completed (revives_used += 1)
    ReviveEligible --> Ready: Tap RESTART (Forfeits run, submits score)
    RunOver --> Ready: Tap RESTART (New Run)

    Ready --> LeaderboardModal: Tap LEADERBOARD
    Dead --> LeaderboardModal: Tap LEADERBOARD
    LeaderboardModal --> Ready: Close / Back
    LeaderboardModal --> Dead: Close / Back
```

### 4.1 Detailed State Reference

| State | Physics & Motion | Collision Rules | Camera Behavior | UI / Visual Elements |
| :--- | :--- | :--- | :--- | :--- |
| **`Ready`** | Hover oscillation at $(160, 400)$; horizontal barrel. | Collisions disabled. | Locked at $(240, 400)$. | "FLAPPY GUN" logo, "TAP TO SHOOT", "LEADERBOARD" button. |
| **`Flying (NormalFlight)`** | Active recoil impulses, angular torque, gravity. | Full collision against pipes, targets, and world bounds. | Tracks gun with $+80\text{px}$ lead and vertical lerp dampening. | Minimal in-game HUD score counter. |
| **`Flying (Invulnerable)`** | Respawn at `death_pos` with soft upward drift $\vec{V}=(0, -80)$. | **Immune to fatal hazard collisions.** | Instantly recenters on `death_pos`. | Retained score, golden shield aura, 16 Hz sprite flicker. |
| **`Dead (ReviveEligible)`** | Gun tumbles into ground; BGM ducks to 0.18. | Collisions disabled. | Static at point of death; screenshake decays. | Panel: Current score, best score, **`▶ REVIVE (X LEFT)`**, **`RESTART`**, **`LEADERBOARD`**. |
| **`Dead (RunOver)`** | Defeat tumble; final score submitted to API. | Collisions disabled. | Static at point of death. | Panel: Current score, best score, **`RESTART`**, **`LEADERBOARD`** (`REVIVE` hidden). |
| **`LeaderboardModal`** | World simulation paused behind dark backdrop. | Collisions disabled. | Preserved underlying camera. | Modal card: Top 5 badges (🥇🥈🥉4. 5.), personal rank, `REFRESH`, `BACK`. |

---

## 5. Audiovisual "Game Juice" Checklist

### 5.1 Visual Juice & Micro-Animations
- **Muzzle Flash**: 1-frame explosive flare + smoke puff at gun muzzle marker.
- **Squash & Stretch**: Gun scales horizontally on fire (`vec2(0.55, 0.32)`), snapping back elastically.
- **Shell Ejection**: Brass shell casing flung with random angular velocity and gravity bounce.
- **Camera Trauma Shake**: Decay-based trauma proportional to caliber ($offset = trauma^2 \times max\_shake$).
- **Hitstop (Micro Freeze-frame)**: 0.04-second time-scale freeze on destroying obstacles or near-miss scrapes.
- **Screen Flash**: 1-frame translucent white/amber flash on critical events and revives.
- **Invulnerability Flicker**: 1.8-second golden pulse / opacity flicker ($\sin(t \times 24.0) > 0.0$ between 0.4 and 1.0).

### 5.2 Audio Design & Dynamic Mixing
- **Shooting**: Bass-heavy mechanical crack + spring rattle.
- **Die**: Heavy impact crunch on hazard collision.
- **Hit**: Crisp glass/metal shatter on target destruction.
- **Score Chime**: Crisp reward bell on clearing pipe gates.
- **Revive Stinger**: Energetic upward power-up chord when resuming run.
- **Dynamic BGM Ducking**:
  - Gameplay: Full volume (`0.50`).
  - Defeat (`Dead`): Ducked to background murmur (`0.18`).
  - Rewarded Ad Playback: Fully muted (`0.0`).
  - Revive / Restart: Instantly restored (`0.50`).

---

## 6. Full-Screen Display & Viewport Scaling (Zero Letterboxing)

### 6.1 Dynamic Viewport Expansion Formula
- **Base Canvas**: Canonical $480 \times 800$ portrait design units.
- **Dynamic Height Expansion**: On tall modern mobile screens ($> 3:5$ aspect ratio, e.g. 18:9, 19.5:9, 20:9), virtual width remains locked at 480 while virtual height expands dynamically:
  $$\text{scale} = \frac{\text{screen\_width}}{480.0}$$
  $$\text{virtual\_height} = 480.0 \times \frac{\text{screen\_height}}{\text{screen\_width}}$$
- **Zero Distortion**: Uniform scaling across both axes preserves true 1:1 pixel aspect ratio with zero stretching.

### 6.2 Visual Anchoring Architecture
- **Sky**: Stretched across dynamic $[virtual\_width, virtual\_height]$ bounds.
- **Ground**: Grass line fixed at $y = 690.0$; dirt body extends dynamically to cover the lower viewport edge.
- **Pipes**: Rendered with $900\text{px}$ vertical sprite height to guarantee no visible off-screen clipping.
- **UI Centering**: Ready screen, Game Over panel, and Leaderboard modal vertically centered at $virtual\_height \times 0.5$.
- **Android Immersive Mode**: Fullscreen sticky immersive mode enabled in `MainActivity.java` with display cutout support and zero system bar padding.
