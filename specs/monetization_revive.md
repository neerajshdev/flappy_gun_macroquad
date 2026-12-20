# Monetization & Revive Specification: Rewarded Ads & Run Continuation

**Part of:** [FlappyGun Specification Driven Development (SDD)](./index.md)

---

## 1. Overview & Monetization Philosophy

FlappyGun operates on a **player-friendly, zero-interruption monetization model**:

- **Rewarded Video Ads Only**: The single monetization touchpoint is opt-in rewarded video.
- **Zero In-Game Intrusions**: Banners and interstitials are **strictly forbidden**. Monetization never disrupts active runs or the instant-restart loop.
- **The Rewarded Contract**: Each revive requires a verified completed rewarded ad view (`RewardEarned`). Early dismissal grants no revive and does not deduct from the allowance.
- **Built-in Impression Cap**: The run revive limit (`MAX_REVIVES = 2`) enforces a natural ceiling of at most 2 rewarded ads per run.
- **Strict Reward Integrity (No Free Revives)**: If no ad is filled or available, the player is not granted a free revive. The button communicates availability and allows retrying or restarting.

---

## 2. Revive Mechanics & Spatial Respawn Rules

### 2.1 Spatial Placement & Kinematics
1. **Horizontal Position**: Respawn coordinates align with the exact collision position ($X = \text{death\_pos}.x$).
2. **Vertical Boundary Clamping**:
   $$Y_{\text{respawn}} = \text{clamp}(\text{death\_pos}.y, 120.0, 580.0)$$
   Guarantees the gun never spawns inside the ceiling ($y < 120$) or ground collision plane ($y > 580$).
3. **Kinematic Reset**:
   - Linear velocity resets to a soft upward drift: $\vec{V} = (0.0, -80.0)$.
   - Angular velocity zeroed: $\omega = 0.0$.
   - Barrel orientation restored horizontally: $\theta = 0.0\text{ rad}$.

### 2.2 Invulnerability Shield & Obstacle Clearance
- **Duration**: $1.8\text{ seconds}$ post-revive immunity (`invulnerability_timer = 1.8`).
- **Collision Immunity**: `check_collision()` returns `false` during invulnerability.
- **Hazard Clearing Corridor**: Any obstacle pipe pair in $[X - 60.0, X + 80.0]$ is marked cleared to provide an unobstructed recovery lane.
- **Score Preservation**: Current run score is preserved and accumulates continuously.

---

## 3. Ad-Gated Revive State Machine

```mermaid
stateDiagram-v2
    [*] --> Dead_Evaluate: Hazard Collision

    state Dead_Evaluate {
        CheckAllowance: Evaluate revives_used vs MAX_REVIVES (2)
    }

    Dead_Evaluate --> Dead_ReviveEligible: revives_used < 2
    Dead_Evaluate --> Dead_RunOver: revives_used == 2

    state Dead_ReviveEligible {
        [*] --> AdPrefetch: Enter (Trigger background ad prefetch)
        AdPrefetch --> PromptReady: Ad prefetched / idle

        PromptReady --> AdLoading: Tap "▶ REVIVE (X LEFT)"
        AdLoading --> AdPlaying: Ad cached & ready
        AdLoading --> AdRetry: No ad cached (Wait up to 2.0s)

        AdRetry --> AdPlaying: Re-fetch succeeded
        AdRetry --> AdUnavailable: Re-fetch failed (after 1 attempt)

        AdPlaying --> RewardGranted: User finishes ad (RewardEarned)
        AdPlaying --> PromptReady: User closes early (No reward, revive preserved)

        AdUnavailable --> PromptReady: Tap "AD UNAVAILABLE — RETRY"
    }

    RewardGranted --> Flying_Invulnerable: revives_used += 1, 1.8s shield
    PromptReady --> Ready: Tap "RESTART" (Run finalized, submit score)
    Dead_RunOver --> Ready: Tap "RESTART" (Run finalized, submit score)
```

---

## 4. No-Fill Fallback & Failure Policies

Ad networks experience latency, timeouts, and fill deficits. System stability is paramount:

| Scenario | Action | Player Experience |
| :--- | :--- | :--- |
| **Normal Path** | Prefetched ad displays immediately on button press. | BGM mutes, video plays, reward applies on completion. |
| **Ad Pending** | Button transitions to `LOADING AD…` for up to $2.0\text{s}$. | Temporary spinner, touch input locked. |
| **No-Fill / Timeout** | 1 automatic retry allowed. If still unfilled, trigger `RewardedUnavailable`. | Button displays **`AD UNAVAILABLE — RETRY`**. No free revive granted. |
| **Network Loss** | SDK fails gracefully; error caught inside worker channel. | No crash. Button shows unavailable state; player may retry or tap `RESTART`. |
| **Early Dismissal** | Player closes ad before completion callback. | Returned to Game Over screen. Revive count remains unchanged. |

---

## 5. UI Layout & Audiovisual Feedback

### 5.1 Game Over Screen Variations

```
+---------------------------------------+
|              GAME OVER                |
|           SCORE: 42   BEST: 88        |
|                                       |
|  [ ▶ REVIVE (2 LEFT) ]   <- Green     |  (Visible only when
|  [     RESTART       ]   <- Slate     |   revives_used < 2)
|  [   LEADERBOARD     ]   <- Gold      |
+---------------------------------------+
```

- **Revive Button (`revives_used < 2`)**:
  - Text: `▶ REVIVE (2 LEFT)` or `▶ REVIVE (1 LEFT)`.
  - Palette: Green background (`#28A745`) with gold border.
  - Loading State: `LOADING AD…` (`#6C7A89`) with disabled touch state.
  - Unavailable State: `AD UNAVAILABLE — RETRY` in amber (`#FFC107`).
- **Run Over Screen (`revives_used == 2`)**:
  - Revive button is omitted; `RESTART` takes primary focus.

### 5.2 Audiovisual Juice Integration
- **Audio Ducking**: BGM muted (`0.0`) during ad playback; restored to full (`0.50`) on revive or return.
- **Revive Activation**:
  - Energetic upward power-up audio chord.
  - Golden 1-frame screen flash (`Color::new(1.0, 0.85, 0.3, 0.45)`).
  - Gun sprite oscillates at 16 Hz ($\sin(t \times 24.0) > 0.0$) with golden aura shield.

---

## 6. Privacy & Consent Compliance (GDPR / CCPA / COPPA)

- **Pre-Initialization Consent**: Consent dialog displayed on initial launch prior to any ad SDK initialization.
- **Persistence**: Player consent choice persisted locally in `ads_consent.json`.
- **Consent-Denied Experience**: Users declining tracking receive non-personalized contextual ads; revives remain fully accessible.
- **Zero PII**: No personally identifiable information is collected, logged, or forwarded to external providers.
- **Policies Supported**: GDPR (EU), CCPA/CPRA (California), and Google Play Families Child-Directed requirements.

### 6.1 In-App Privacy Policy Link (Store & GDPR/CCPA Requirement)

Google Play and ad-mediation providers (Appodeal) require the publisher's privacy
policy to be reachable **inside the app**, not only on the Play Store listing.

- **URL (single source of truth)**: `https://www.chikuapps.com/privacy/flappygun` —
  constant `platform::PRIVACY_POLICY_URL` in `src/platform.rs`, mirrored by
  `PlatformManager.PRIVACY_POLICY_URL` in Java (keep both in sync).
- **Page Content Responsibility**: The hosted page must disclose IP address and
  Android Advertising ID (GAID) collection and link
  `https://www.appodeal.com/privacy-policy` (Appodeal provider disclosure).
- **Placement**: Ready (title) screen, bottom-center small underlined link
  `PRIVACY POLICY` below the LEADERBOARD button.
- **Interaction**: Tap → click SFX → opens the URL in the **system browser**
  (no in-app webview). Tapping the link never launches a run.
- **Android Bridge**: Reuses the command-queue pattern of `src/ads.rs`:
  `platform.rs` queues `CMD_OPEN_PRIVACY_POLICY = 1` → `PlatformNative.takeCommand()`
  polled every ~100 ms by `PlatformManager` (Java) → `Intent(ACTION_VIEW)`.
  A missing browser (`ActivityNotFoundException`) is logged, never crashes.
- **Desktop**: Direct spawn of the platform's default URL handler
  (`xdg-open` / `open` / `cmd /C start`), best-effort with an error log.


---

## 7. Tunable Parameters & Constants

| Constant | Value | Purpose |
| :--- | :--- | :--- |
| `MAX_REVIVES` | `2` | Maximum revives permitted per run |
| `INVULNERABILITY_DURATION_S` | `1.8` | Duration of post-revive collision immunity |
| `RESPAWN_IMPULSE_Y` | `-80.0` | Soft buoyant upward vertical speed on respawn |
| `RESPAWN_SAFE_Y_MIN` | `120.0` | Upper ceiling boundary for respawn clamping |
| `RESPAWN_SAFE_Y_MAX` | `580.0` | Lower ground boundary for respawn clamping |
| `CLEAR_OBSTACLE_RADIUS_X` | `(-60.0, 80.0)` | X-range around death point where pipes are cleared |
| `AD_REFETCH_TIMEOUT_S` | `2.0` | Maximum wait deadline for ad fetch retry |
| `AD_LOAD_RETRY_COUNT` | `1` | Automatic retry attempts before unavailable display |
| `SIMULATED_AD_SECONDS` | `0.0` | Desktop/debug build simulated ad duration |
