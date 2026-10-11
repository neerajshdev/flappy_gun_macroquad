# Feature Spec: Online Global Leaderboard (Rust Client Integration)

## 1. Overview
FlappyGun features an online global leaderboard displaying the **Top 5 all-time scores** across worldwide players, powered by the deployed Elysia / Prisma backend at:
`https://mf03983wp0pxdias0zi0clxk.sin.prisma.build`

---

## 2. Client Architecture (`src/leaderboard.rs`)

### 2.1 Non-Blocking Background Worker
- **Thread Model**: Macroquad's frame loop runs synchronously on the main thread at 60–120 FPS. To prevent any network latency or TLS handshakes from stalling the frame rate, HTTP calls run on a dedicated worker thread using `std::sync::mpsc` channels.
- **Commands & Responses**:
  - `WorkerCmd::Authenticate { device_id, display_name }`
  - `WorkerCmd::SubmitScore { token, score }`
  - `WorkerCmd::FetchTop5`
  - `WorkerCmd::FetchMyRank { token }`
- **Main Loop Polling**: The main game loop calls `leaderboard.update()` each frame, draining completed responses via `try_recv()`.

```mermaid
sequenceDiagram
    participant Main as Macroquad Loop (src/game.rs)
    participant Worker as Worker Thread (src/leaderboard.rs)
    participant API as Deployed Leaderboard Backend

    Note over Main: App launch & load lb_auth.json
    Main->>Worker: WorkerCmd::Authenticate { device_id, display_name }
    Main->>Worker: WorkerCmd::FetchTop5
    
    Worker->>API: POST /auth/guest
    API-->>Worker: HTTP 200 { token, player_id, best_score }
    Worker-->>Main: WorkerResp::AuthSuccess
    
    Worker->>API: GET /leaderboard?limit=5
    API-->>Worker: HTTP 200 { top_scores: [...] }
    Worker-->>Main: WorkerResp::FetchSuccess
    
    Note over Main: Render top 5 without frame drops
    
    opt On Player Defeat (GunState::Dead)
        Main->>Worker: WorkerCmd::SubmitScore { token, score }
        Worker->>API: POST /scores (Authorization: Bearer <token>)
        API-->>Worker: HTTP 200 { is_new_best, rank, best_score }
        Worker-->>Main: WorkerResp::SubmitSuccess
    end
```

### 2.2 Offline Persistence & Caching
- **Auth Storage (`lb_auth.json`)**: Persists `player_name`, `device_id`, `auth_token`, `player_id`, `cached_best_score`, and `cached_rank`.
- **Top 5 Cache (`lb_cache.json`)**: Persists the most recently fetched leaderboard rows. If offline or loading, cached entries render immediately for instantaneous UI feedback.
- **Storage Directory**:
  - Android: `/data/data/com.chikuapps.flappygun/files/`
  - Desktop: Current working directory

---

## 3. API Endpoints

### 3.1 Guest Authentication
- **Endpoint**: `POST /auth/guest`
- **Headers**: `Content-Type: application/json`
- **Payload**:
  ```json
  {
    "device_id": "32-character-hex-string",
    "display_name": "RustPlayer"
  }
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

### 3.2 Score Submission
- **Endpoint**: `POST /scores`
- **Headers**: `Content-Type: application/json`, `Authorization: Bearer <token>`
- **Payload**:
  ```json
  {
    "score": 10
  }
  ```
- **Response**:
  ```json
  {
    "is_new_best": true,
    "best_score": 10,
    "rank": 3
  }
  ```

### 3.3 Top 5 Leaderboard
- **Endpoint**: `GET /leaderboard?limit=5`
- **Response**:
  ```json
  {
    "top_scores": [
      {
        "rank": 1,
        "name": "Neeraj",
        "score": 14,
        "provider": "guest",
        "player_id": "c859d890-dbe1-4f52-ad9a-0f3f9196bc16"
      }
    ]
  }
  ```

### 3.4 Personal Rank
- **Endpoint**: `GET /leaderboard/me`
- **Headers**: `Authorization: Bearer <token>`
- **Response**:
  ```json
  {
    "display_name": "RustPlayer",
    "best_score": 10,
    "rank": 3
  }
  ```

---

## 4. In-Game UI Integration (`src/ui.rs`)

### 4.1 Access Buttons
- **Ready Screen**: `LEADERBOARD` button at $y = 600.0$.
- **Game Over Screen**: `LEADERBOARD` button below `RESTART`.

### 4.2 Leaderboard Modal
- **Medal Accents**:
  - 1st Place: Gold circle badge with black "1"
  - 2nd Place: Silver circle badge with black "2"
  - 3rd Place: Bronze circle badge with black "3"
  - 4th & 5th Place: Crisp rank text
- **Player Highlighting**: If the current player is ranked in the top 5, their row displays with a warm golden highlight, gold text, and a `(YOU)` tag.
- **Personal Best Footer**: Displays `YOUR BEST: <score> | RANK: #<rank>`.
- **Action Buttons**: `REFRESH` (re-triggers `GET /leaderboard`) and `BACK` (closes modal).
