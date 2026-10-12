# Systems & Architecture Specification: Threading, Networking & Provider Layers

**Part of:** [FlappyGun Specification Driven Development (SDD)](./index.md)

---

## 1. Non-Blocking Asynchronous Threading Model

The Macroquad frame loop executes synchronously on the main thread at **60–120 FPS**. To preserve smooth rendering without frame pacing spikes:

- **Zero Blocking I/O**: Network requests, TLS handshakes, disk persistence, and Ad SDK calls are strictly forbidden on the main thread.
- **Worker Thread Channels**: Background tasks run on dedicated threads communicating with the game loop exclusively via `std::sync::mpsc` channels.
- **Non-Blocking Polling**: The main loop polls responses with `try_recv()` at the start of each frame.

```mermaid
sequenceDiagram
    participant Main as Main Game Thread (60-120 FPS)
    participant LB as Leaderboard Worker Thread
    participant AD as Ad Provider Layer (JNI / Stub)

    Note over Main: Frame Start: Poll Channels
    Main->>LB: rx_lb_resp.try_recv()
    Main->>AD: rx_ad_event.try_recv()

    Note over Main: Game Logic & Rendering
    alt Score Submission Required
        Main->>LB: tx_lb_cmd.send(WorkerCmd::SubmitScore)
    end
    alt Revive Requested
        Main->>AD: tx_ad_cmd.send(AdCmd::ShowRewarded)
    end

    Note over LB,AD: Asynchronous I/O executes concurrently
    LB-->>Main: WorkerResp::SubmitSuccess
    AD-->>Main: AdEvent::RewardEarned
```

---

## 2. Online Global Leaderboard System (`src/leaderboard.rs`)

### 2.1 Backend Specification
- **Base Endpoint**: `https://mf03983wp0pxdias0zi0clxk.sin.prisma.build`
- **Client Networking**: `minreq` with `rustls` and `webpki-roots` (pure Rust, zero OpenSSL dependencies).

### 2.2 REST API Endpoints

#### 1. Guest Authentication
- **Method & Route**: `POST /auth/guest`
- **Request Payload**:
  ```json
  { "device_id": "32-character-hex-string", "display_name": "RustPlayer" }
  ```
- **Response**:
  ```json
  {
    "token": "JWT_TOKEN_STRING",
    "player_id": "UUID_STRING",
    "display_name": "RustPlayer",
    "best_score": 0
  }
  ```

#### 2. Score Submission
- **Method & Route**: `POST /scores`
- **Headers**: `Authorization: Bearer <token>`, `Content-Type: application/json`
- **Request Payload**:
  ```json
  { "score": 42 }
  ```
- **Response**:
  ```json
  { "is_new_best": true, "best_score": 42, "rank": 4 }
  ```

#### 3. Top 5 Global Leaderboard
- **Method & Route**: `GET /leaderboard?limit=5`
- **Response**:
  ```json
  {
    "top_scores": [
      { "rank": 1, "name": "Ace", "score": 112, "provider": "guest", "player_id": "..." },
      { "rank": 2, "name": "Gunner", "score": 95, "provider": "guest", "player_id": "..." },
      { "rank": 3, "name": "Neeraj", "score": 88, "provider": "guest", "player_id": "..." },
      { "rank": 4, "name": "Hawk", "score": 74, "provider": "guest", "player_id": "..." },
      { "rank": 5, "name": "Pilot", "score": 62, "provider": "guest", "player_id": "..." }
    ]
  }
  ```

#### 4. Personal Rank
- **Method & Route**: `GET /leaderboard/me`
- **Headers**: `Authorization: Bearer <token>`
- **Response**:
  ```json
  { "display_name": "RustPlayer", "best_score": 88, "rank": 3 }
  ```

---

## 3. Ad Provider Layer (`src/ads.rs`)

### 3.1 Architecture & Separation of Concerns
Game logic is strictly decoupled from third-party ad networks through the `AdProvider` abstraction:

| Target Platform | Provider Implementation | Mechanism |
| :--- | :--- | :--- |
| **Android** | `AndroidAdProvider` | Native JNI bridge to `MainActivity.java` (`@Keep` annotated methods) |
| **Desktop / Debug** | `MockAdProvider` | Instant auto-reward stub (`SIMULATED_AD_SECONDS = 0.0`) |

### 3.2 Channel Enums & Command Queue

```rust
pub enum AdCmd {
    InitializeConsented,
    CacheRewarded,
    ShowRewarded,
}

pub enum AdEvent {
    RewardedCached,
    RewardedUnavailable,
    RewardedShown,           // Mute BGM, freeze world sim
    RewardEarned,           // Earned callback from SDK -> grant revive
    RewardedDismissedEarly, // Closed without finishing -> retain revives
}
```

- **Idempotency**: An internal guard flag prevents handling duplicate terminal callbacks (e.g. `RewardEarned` followed immediately by `RewardedDismissedEarly`).

### 3.3 Appodeal SDK Integration (Android)

Concrete `AndroidAdProvider` implementation backed by the [Appodeal](https://appodeal.com) mediation SDK.

- **SDK Version**: `com.appodeal.ads.sdk:core:4.4.0` (Java 11, `minSdk 24`) plus rewarded-capable network adapters (`bidmachine`, `applovin`, `ironsource`, `unity_ads`, `yandex`). The legacy `com.appodeal.ads:sdk` artifact is the 3.x full-package and must not be used. The AdMob adapter is intentionally omitted until an AdMob `APPLICATION_ID` meta-data is configured (it crashes at runtime otherwise).
- **Gradle Repository**: `maven { url = uri("https://artifactory.appodeal.com/appodeal") }` in `settings.gradle.kts`.
- **Ad Format**: `Appodeal.REWARDED_VIDEO` only — banners/interstitials are never initialized (`monetization_revive.md` §1).
- **Test vs. Production Ads**: Debug builds (`ApplicationInfo.FLAG_DEBUGGABLE`) call `Appodeal.setTesting(true)` before `initialize()` — test ads only (100% fill rate, near-instant loads) with verbose SDK logging (`LogLevel.verbose`). Only release builds request real ads.
- **Java Classes** (package `com.chikuapps.game.flappygun`):
  - `AdManager` — singleton owning Appodeal init, `cacheRewarded()`, `showRewarded()`, and the `RewardedVideoCallbacks` listener. Holds the `Activity` from `MainActivity.onCreate` and polls Rust commands every ~100 ms on the main thread.
  - `AdNative` — `native static` JNI methods forming the bidirectional bridge.
- **JNI Bridge (`src/ads.rs`, no external JNI crate)**:
  - **Rust → Java**: `AdNative.takeCommand()` polls a `Mutex<VecDeque<u8>>` command queue (`1` = cache, `2` = show); the `AndroidAdProvider` enqueues commands instead of upcalling the SDK.
  - **Java → Rust**: `AdNative.onRewardCached/Shown/Earned/DismissedEarly/Unavailable` push `AdEvent`s into a global `mpsc` sender.
- **No-Fill**: `showRewarded()` checks `Appodeal.isLoaded`; on a miss it caches and re-checks once after 2 s (`AD_REFETCH_TIMEOUT_MS = 2000`), then emits `onRewardUnavailable` (no free revive).
- **Consent (GDPR/CCPA)**: Appodeal's bundled Stack Consent Manager auto-requests consent in the EEA on `initialize()` and serves non-personalized ads when consent is denied; rewarded revives remain available.
- **App Key**: `AdManager.APPODEAL_APP_KEY` constant — replace with the production key.
- **Manifest**: `res/xml/network_security_config.xml` (cleartext ad delivery); location permissions stripped with `tools:node="remove"`.

---

## 4. Offline Persistence & Storage Architecture

### 4.1 Storage Files & Schemas
- **`lb_auth.json`**: Persists authentication token, player identity, and cached personal best.
- **`lb_cache.json`**: Caches the latest Top 5 rows to provide instant rendering without network lag.
- **`ads_consent.json`**: Persists user GDPR/CCPA consent decisions.

### 4.2 Storage Resolution
- **Android**: `/data/data/com.chikuapps.game.flappygun/files/`
- **Desktop**: Local workspace / working directory.

---

## 5. Data Models & Struct Contracts

```mermaid
classDiagram
    class LeaderboardAuth {
        +String device_id
        +String player_name
        +String auth_token
        +String player_id
        +u32 cached_best_score
        +u32 cached_rank
    }

    class LeaderboardEntry {
        +u32 rank
        +String name
        +u32 score
        +String player_id
    }

    class AdConsentState {
        +bool consent_collected
        +bool personalized_ads_allowed
        +String consent_timestamp
    }

    class GameRunStats {
        +u32 score
        +u32 revives_used
        +Vec2 death_pos
        +f32 invulnerability_timer
    }

    LeaderboardAuth --> LeaderboardEntry : queries
    GameRunStats --> LeaderboardAuth : submits score on terminate
    GameRunStats --> AdConsentState : validates before ad request
```

---

## 6. In-Game Modal & UI Systems (`src/ui.rs`)

### 6.1 Leaderboard Modal Specification
- **Medal Ranks**:
  - 1st Place: Gold circle badge 🥇
  - 2nd Place: Silver circle badge 🥈
  - 3rd Place: Bronze circle badge 🥉
  - 4th & 5th: Clean numeral rank text
- **Player Highlighting**: If the current player appears in Top 5, their row renders in vibrant gold highlight with a `(YOU)` tag.
- **Footer**: Displays `YOUR BEST: <score> | RANK: #<rank>`.
- **Navigation Buttons**: `REFRESH` (re-triggers fetch) and `BACK` (restores previous state).
