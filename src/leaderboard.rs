use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

pub const API_BASE_URL: &str = "https://mf03983wp0pxdias0zi0clxk.sin.prisma.build";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LeaderboardEntry {
    pub rank: u32,
    pub name: String,
    pub score: u32,
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub player_id: String,
    #[serde(default)]
    pub is_me: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct AuthState {
    pub player_name: String,
    pub device_id: String,
    pub auth_token: String,
    pub player_id: String,
    pub cached_best_score: u32,
    pub cached_rank: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum LeaderboardStatus {
    Idle,
    Loading,
    Success,
    Error(String),
}

// ── HTTP Request & Response Payload Types ─────────────────────────────────────

#[derive(Serialize)]
struct GuestAuthRequest<'a> {
    device_id: &'a str,
    display_name: &'a str,
}

#[derive(Deserialize)]
struct GuestAuthResponse {
    token: String,
    player_id: String,
    #[serde(default)]
    display_name: String,
    #[serde(default)]
    best_score: u32,
}

#[derive(Serialize)]
struct SubmitScoreRequest {
    score: u32,
}

#[derive(Deserialize)]
struct SubmitScoreResponse {
    #[serde(default)]
    is_new_best: bool,
    #[serde(default)]
    best_score: u32,
    #[serde(default)]
    rank: u32,
}

#[derive(Deserialize)]
struct TopScoresResponse {
    top_scores: Vec<LeaderboardEntry>,
}

#[derive(Deserialize)]
struct MyRankResponse {
    #[serde(default)]
    #[allow(dead_code)]
    display_name: String,
    #[serde(default)]
    best_score: u32,
    #[serde(default)]
    rank: u32,
}

// ── Background Worker Channel Types ──────────────────────────────────────────

enum WorkerCmd {
    Authenticate { device_id: String, display_name: String },
    SubmitScore { token: String, score: u32 },
    FetchTop5,
    FetchMyRank { token: String },
}

enum WorkerResp {
    AuthSuccess {
        token: String,
        player_id: String,
        display_name: String,
        best_score: u32,
    },
    AuthFailed(String),
    SubmitSuccess {
        #[allow(dead_code)]
        is_new_best: bool,
        rank: u32,
        best_score: u32,
    },
    SubmitFailed(String),
    FetchSuccess(Vec<LeaderboardEntry>),
    FetchFailed(String),
    MyRankSuccess {
        rank: u32,
        best_score: u32,
    },
}

// ── Leaderboard Manager ───────────────────────────────────────────────────────

pub struct LeaderboardManager {
    pub auth: AuthState,
    pub top5: Vec<LeaderboardEntry>,
    pub status: LeaderboardStatus,
    pending_score: Option<u32>,
    tx_cmd: Sender<WorkerCmd>,
    rx_resp: Receiver<WorkerResp>,
}

impl LeaderboardManager {
    pub fn new() -> Self {
        let mut auth = AuthState::load();
        if auth.device_id.is_empty() {
            auth.device_id = generate_device_id();
            if auth.player_name.is_empty() {
                auth.player_name = "Anonymous".to_string();
            }
            auth.save();
        }

        let cached_top5 = load_cached_top5();

        let (tx_cmd, rx_cmd) = channel::<WorkerCmd>();
        let (tx_resp, rx_resp) = channel::<WorkerResp>();

        // Spawn background worker thread for non-blocking HTTP requests
        thread::spawn(move || {
            worker_loop(rx_cmd, tx_resp);
        });

        // Trigger initial authentication & leaderboard fetch
        let _ = tx_cmd.send(WorkerCmd::Authenticate {
            device_id: auth.device_id.clone(),
            display_name: auth.player_name.clone(),
        });
        let _ = tx_cmd.send(WorkerCmd::FetchTop5);

        let initial_status = if cached_top5.is_empty() {
            LeaderboardStatus::Loading
        } else {
            LeaderboardStatus::Success
        };

        Self {
            auth,
            top5: cached_top5,
            status: initial_status,
            pending_score: None,
            tx_cmd,
            rx_resp,
        }
    }

    pub fn is_authenticated(&self) -> bool {
        !self.auth.auth_token.is_empty()
    }

    pub fn submit_score(&mut self, score: u32) {
        if score == 0 {
            return;
        }

        if !self.is_authenticated() {
            self.pending_score = Some(score);
            self.authenticate();
            return;
        }

        let _ = self.tx_cmd.send(WorkerCmd::SubmitScore {
            token: self.auth.auth_token.clone(),
            score,
        });
    }

    pub fn fetch_top5(&mut self) {
        self.status = LeaderboardStatus::Loading;
        let _ = self.tx_cmd.send(WorkerCmd::FetchTop5);
    }

    pub fn authenticate(&mut self) {
        let _ = self.tx_cmd.send(WorkerCmd::Authenticate {
            device_id: self.auth.device_id.clone(),
            display_name: self.auth.player_name.clone(),
        });
    }

    pub fn update(&mut self) {
        while let Ok(resp) = self.rx_resp.try_recv() {
            match resp {
                WorkerResp::AuthSuccess {
                    token,
                    player_id,
                    display_name,
                    best_score,
                } => {
                    self.auth.auth_token = token;
                    self.auth.player_id = player_id;
                    if !display_name.is_empty() {
                        self.auth.player_name = display_name;
                    }
                    self.auth.cached_best_score = self.auth.cached_best_score.max(best_score);
                    self.auth.save();

                    // If a score submission was pending during auth, submit it now
                    if let Some(pending) = self.pending_score.take() {
                        let _ = self.tx_cmd.send(WorkerCmd::SubmitScore {
                            token: self.auth.auth_token.clone(),
                            score: pending,
                        });
                    }

                    // Also fetch my current rank
                    let _ = self.tx_cmd.send(WorkerCmd::FetchMyRank {
                        token: self.auth.auth_token.clone(),
                    });
                }
                WorkerResp::AuthFailed(err) => {
                    if self.top5.is_empty() {
                        self.status = LeaderboardStatus::Error(err);
                    }
                }
                WorkerResp::SubmitSuccess {
                    is_new_best: _,
                    rank,
                    best_score,
                } => {
                    self.auth.cached_rank = rank;
                    self.auth.cached_best_score = self.auth.cached_best_score.max(best_score);
                    self.auth.save();
                    // Refresh top 5 after posting new score
                    let _ = self.tx_cmd.send(WorkerCmd::FetchTop5);
                }
                WorkerResp::SubmitFailed(err) => {
                    if err.contains("401") {
                        self.auth.auth_token.clear();
                        self.authenticate();
                    }
                }
                WorkerResp::FetchSuccess(mut entries) => {
                    // Mark rows belonging to the current player
                    for entry in entries.iter_mut() {
                        entry.is_me = !self.auth.player_id.is_empty()
                            && entry.player_id == self.auth.player_id;
                    }
                    self.top5 = entries;
                    save_cached_top5(&self.top5);
                    self.status = LeaderboardStatus::Success;

                    // If authenticated, also refresh personal rank
                    if self.is_authenticated() {
                        let _ = self.tx_cmd.send(WorkerCmd::FetchMyRank {
                            token: self.auth.auth_token.clone(),
                        });
                    }
                }
                WorkerResp::FetchFailed(err) => {
                    if self.top5.is_empty() {
                        self.status = LeaderboardStatus::Error(err);
                    } else {
                        // Keep displaying cached entries if server is unreachable
                        self.status = LeaderboardStatus::Success;
                    }
                }
                WorkerResp::MyRankSuccess { rank, best_score } => {
                    self.auth.cached_rank = rank;
                    self.auth.cached_best_score = self.auth.cached_best_score.max(best_score);
                    self.auth.save();
                }
            }
        }
    }
}

// ── Background Worker Loop ───────────────────────────────────────────────────

fn worker_loop(rx_cmd: Receiver<WorkerCmd>, tx_resp: Sender<WorkerResp>) {
    while let Ok(cmd) = rx_cmd.recv() {
        match cmd {
            WorkerCmd::Authenticate { device_id, display_name } => {
                match http_auth(&device_id, &display_name) {
                    Ok(res) => {
                        let _ = tx_resp.send(WorkerResp::AuthSuccess {
                            token: res.token,
                            player_id: res.player_id,
                            display_name: res.display_name,
                            best_score: res.best_score,
                        });
                    }
                    Err(e) => {
                        let _ = tx_resp.send(WorkerResp::AuthFailed(e));
                    }
                }
            }
            WorkerCmd::SubmitScore { token, score } => {
                match http_submit_score(&token, score) {
                    Ok(res) => {
                        let _ = tx_resp.send(WorkerResp::SubmitSuccess {
                            is_new_best: res.is_new_best,
                            rank: res.rank,
                            best_score: res.best_score,
                        });
                    }
                    Err(e) => {
                        let _ = tx_resp.send(WorkerResp::SubmitFailed(e));
                    }
                }
            }
            WorkerCmd::FetchTop5 => {
                match http_fetch_top5() {
                    Ok(entries) => {
                        let _ = tx_resp.send(WorkerResp::FetchSuccess(entries));
                    }
                    Err(e) => {
                        let _ = tx_resp.send(WorkerResp::FetchFailed(e));
                    }
                }
            }
            WorkerCmd::FetchMyRank { token } => {
                if let Ok(res) = http_fetch_my_rank(&token) {
                    let _ = tx_resp.send(WorkerResp::MyRankSuccess {
                        rank: res.rank,
                        best_score: res.best_score,
                    });
                }
            }
        }
    }
}

// ── HTTP Implementations (via minreq + rustls) ────────────────────────────────

fn http_auth(device_id: &str, display_name: &str) -> Result<GuestAuthResponse, String> {
    let url = format!("{}/auth/guest", API_BASE_URL);
    let body = serde_json::to_string(&GuestAuthRequest {
        device_id,
        display_name,
    })
    .map_err(|e| e.to_string())?;

    let resp = minreq::post(&url)
        .with_header("Content-Type", "application/json")
        .with_body(body)
        .with_timeout(8)
        .send()
        .map_err(|e| format!("Network error: {}", e))?;

    if resp.status_code < 200 || resp.status_code >= 300 {
        return Err(format!("HTTP {}", resp.status_code));
    }

    let parsed: GuestAuthResponse = resp.json().map_err(|e| format!("JSON error: {}", e))?;
    Ok(parsed)
}

fn http_submit_score(token: &str, score: u32) -> Result<SubmitScoreResponse, String> {
    let url = format!("{}/scores", API_BASE_URL);
    let body = serde_json::to_string(&SubmitScoreRequest { score })
        .map_err(|e| e.to_string())?;

    let resp = minreq::post(&url)
        .with_header("Content-Type", "application/json")
        .with_header("Authorization", &format!("Bearer {}", token))
        .with_body(body)
        .with_timeout(8)
        .send()
        .map_err(|e| format!("Network error: {}", e))?;

    if resp.status_code < 200 || resp.status_code >= 300 {
        return Err(format!("HTTP {}", resp.status_code));
    }

    let parsed: SubmitScoreResponse = resp.json().map_err(|e| format!("JSON error: {}", e))?;
    Ok(parsed)
}

fn http_fetch_top5() -> Result<Vec<LeaderboardEntry>, String> {
    let url = format!("{}/leaderboard?limit=5", API_BASE_URL);
    let resp = minreq::get(&url)
        .with_header("Content-Type", "application/json")
        .with_timeout(8)
        .send()
        .map_err(|e| format!("Network error: {}", e))?;

    if resp.status_code < 200 || resp.status_code >= 300 {
        return Err(format!("HTTP {}", resp.status_code));
    }

    let parsed: TopScoresResponse = resp.json().map_err(|e| format!("JSON error: {}", e))?;
    Ok(parsed.top_scores)
}

fn http_fetch_my_rank(token: &str) -> Result<MyRankResponse, String> {
    let url = format!("{}/leaderboard/me", API_BASE_URL);
    let resp = minreq::get(&url)
        .with_header("Content-Type", "application/json")
        .with_header("Authorization", &format!("Bearer {}", token))
        .with_timeout(8)
        .send()
        .map_err(|e| format!("Network error: {}", e))?;

    if resp.status_code < 200 || resp.status_code >= 300 {
        return Err(format!("HTTP {}", resp.status_code));
    }

    let parsed: MyRankResponse = resp.json().map_err(|e| format!("JSON error: {}", e))?;
    Ok(parsed)
}

// ── Persistent Storage Helpers ────────────────────────────────────────────────

fn storage_path(filename: &str) -> PathBuf {
    #[cfg(target_os = "android")]
    {
        let base = PathBuf::from("/data/data/com.chikuapps.flappygun/files");
        let _ = std::fs::create_dir_all(&base);
        base.join(filename)
    }
    #[cfg(not(target_os = "android"))]
    {
        PathBuf::from(filename)
    }
}

impl AuthState {
    pub fn load() -> Self {
        let path = storage_path("lb_auth.json");
        if let Ok(contents) = std::fs::read_to_string(&path) {
            if let Ok(state) = serde_json::from_str::<AuthState>(&contents) {
                return state;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let path = storage_path("lb_auth.json");
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(&path, json);
        }
    }
}

pub fn load_cached_top5() -> Vec<LeaderboardEntry> {
    let path = storage_path("lb_cache.json");
    if let Ok(contents) = std::fs::read_to_string(&path) {
        if let Ok(entries) = serde_json::from_str::<Vec<LeaderboardEntry>>(&contents) {
            return entries;
        }
    }
    Vec::new()
}

pub fn save_cached_top5(entries: &[LeaderboardEntry]) {
    let path = storage_path("lb_cache.json");
    if let Ok(json) = serde_json::to_string(entries) {
        let _ = std::fs::write(&path, json);
    }
}

fn generate_device_id() -> String {
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(123456789);
    let mut state = t as u64;
    let mut next = || -> u32 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 32) as u32
    };
    format!("{:08x}{:08x}{:08x}{:08x}", (t & 0xFFFFFFFF) as u32, next(), next(), next())
}
