# Feature Specification: Run Revive System (Max 2 Revives)

## 1. Overview & Player Intent
FlappyGun features high-stakes arcade gameplay where minor timing misjudgments cause fatal collisions. To offer players a second (and third) chance during high-score runs without undermining the skill requirement:
- **Players are granted up to 2 revives per run**.
- **Upon revival, the player resumes immediately from the position where they died**.
- **Run score is fully preserved**.
- **A 1.8-second invulnerability shield** prevents instant re-death and allows the player to regain tumbling rhythm.

---

## 2. Mechanics & State Architecture

### 2.1 State Tracking
- `revives_used: u32 = 0` (Reset to 0 only when a brand-new run begins via `restart()`).
- `MAX_REVIVES: u32 = 2`.
- `invulnerability_timer: f32 = 0.0` (Counted down during `Flying` state).
- `death_pos: Vec2`: Recorded at the exact moment of collision.

### 2.2 Revival State Machine

```mermaid
stateDiagram-v2
    [*] --> Ready: App Boot / New Run
    Ready --> Flying: Tap Screen (Shoot first bullet)

    state Flying {
        [*] --> NormalFlight
        NormalFlight: Active tumbling & recoil flight

        state Invulnerable {
            Shield: 1.8s hazard collision immunity
            Shield: Respawn at death_pos
        }

        Invulnerable --> NormalFlight: Invulnerability expires (1.8s)
    }

    NormalFlight --> Dead: Obstacle Collision (records death_pos)
    
    state Dead {
        [*] --> CheckRevives
        CheckRevives --> ReviveEligible: revives_used < 2
        CheckRevives --> RunOver: revives_used == 2

        state ReviveEligible {
            Prompt1: REVIVE (X LEFT) + RESTART
        }

        state RunOver {
            Prompt2: RESTART (Score auto-submitted)
        }
    }
    
    ReviveEligible --> Invulnerable: Tap REVIVE (revives_used += 1, score retained)
    ReviveEligible --> Ready: Tap RESTART (Forfeits revives)
    RunOver --> Ready: Tap RESTART (New Run)
```

### 2.3 Respawn Spatial Rules & Hazard Clearance
1. **Coordinates**:
   - $X = \text{death\_pos}.x$
   - $Y = \text{clamp}(\text{death\_pos}.y, 120.0, 580.0)$ (Safely centered within the $480 \times 800$ virtual canvas, avoiding the ceiling and ground).
2. **Kinematics**:
   - Linear velocity reset: $\vec{V} = (0.0, -80.0)$ (Soft buoyant upward drift).
   - Angular velocity dampened: $\omega = 0.0$.
   - Barrel angle reset horizontally ($0.0$ radians), pointing forward.
3. **Collision Skipping**:
   - `invulnerability_timer = 1.8` seconds.
   - During invulnerability, `check_collision()` returns `false`.
4. **Immediate Obstacle Clearance**:
   - Any pipe gap located within $[X - 60.0, X + 80.0]$ is marked as already passed / cleared so the player is not trapped inside pipe collision volumes.

---

## 3. UI Layout & Action Buttons

### 3.1 Game Over Screen Variations

#### A. When Revives Remain (`revives_used < 2`):
- **REVIVE Button**:
  - Positioned prominently directly below the score panel.
  - Text: `REVIVE (2 LEFT)` or `REVIVE (1 LEFT)`
  - Styling: Vibrant green background (`#28A745`) with gold border.
- **RESTART Button**:
  - Positioned below the Revive button.
  - Text: `RESTART`
  - Styling: Slate/neutral button (`#2C3E50`).
- **LEADERBOARD Button**:
  - Text: `LEADERBOARD` in gold.

#### B. When Out of Revives (`revives_used >= 2`):
- The `REVIVE` button is omitted from the layout.
- The `RESTART` button occupies primary focus.
- The `LEADERBOARD` button is positioned below.

---

## 4. Audiovisual Juice Specification

1. **Respawn Stinger**:
   - Energetic audio chord / power-up chime on revive trigger.
   - Background music ducks during death, instantly restored to full 0.50 volume on revive.
2. **Screen Flash**:
   - Golden 1-frame screen flash (`Color::new(1.0, 0.85, 0.3, 0.45)`) upon revive activation.
3. **Invulnerability Flicker & Shield**:
   - While `invulnerability_timer > 0.0`:
     - Gun alpha oscillates at 16 Hz ($\sin(\text{timer} \times 24.0) > 0.0$) between $0.4$ and $1.0$.
     - Translucent golden energy aura drawn around the gun.

---

## 5. Leaderboard & Run Finalization
- If the player revives, their run score does **not** reset.
- Online leaderboard score submission is deferred until the run **officially terminates**:
  - Either the player dies with 0 revives remaining (`revives_used >= 2`), OR
  - The player chooses to tap "RESTART" instead of using an available revive.
