//! Jetons d'accès personnels et authentification de l'endpoint MCP.
//!
//! Un jeton est un secret aléatoire affiché une seule fois ; seul son empreinte
//! SHA-256 est stockée, dans l'objet `users/{userId}/mcp-tokens.json` du compte.
//! Un index global `users/by-mcp-token/{hash}.json` résout le compte en une
//! lecture, sans parcourir les comptes ni stocker le secret dans une clé.

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::extract::{Request, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chrono::{DateTime, SecondsFormat, Utc};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tracing::{info, warn};

use crate::accounts;
use crate::app::AppState;
use crate::storage::{self, Storage};

pub const TOKEN_PREFIX: &str = "docdoc_mcp_";
pub const MAX_TOKENS: usize = 10;
const SECRET_BYTES: usize = 32;
const MAX_LABEL_CHARS: usize = 60;
const LAST_USED_INTERVAL_SECONDS: i64 = 60 * 60;
const RATE_WINDOW: Duration = Duration::from_secs(60);

/// L'identité résolue d'une requête MCP, insérée dans les extensions de la
/// requête HTTP puis relue dans les outils via les `Parts` transmises par `rmcp`.
#[derive(Clone, Debug)]
pub struct McpAuth {
    pub user_id: String,
    pub token_id: String,
    pub email: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpTokenRecord {
    pub id: String,
    pub label: String,
    pub hash: String,
    pub created_at: String,
    #[serde(default)]
    pub last_used_at: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct McpTokenFile {
    #[serde(default = "file_version")]
    pub version: u32,
    #[serde(default)]
    pub tokens: Vec<McpTokenRecord>,
}

fn file_version() -> u32 {
    1
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TokenIndex {
    user_id: String,
    token_id: String,
}

/* ------------------------------------------------------------------ */
/* Génération, format et empreinte                                      */
/* ------------------------------------------------------------------ */

pub fn generate_secret() -> String {
    let mut bytes = [0u8; SECRET_BYTES];
    rand::thread_rng().fill_bytes(&mut bytes);
    format!("{TOKEN_PREFIX}{}", URL_SAFE_NO_PAD.encode(bytes))
}

pub fn is_valid_token_format(token: &str) -> bool {
    token.starts_with(TOKEN_PREFIX)
        && token.len() == TOKEN_PREFIX.len() + 43
        && token[TOKEN_PREFIX.len()..]
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

pub fn hash_secret(secret: &str) -> String {
    let digest = Sha256::digest(secret.as_bytes());
    hex::encode(digest)
}

fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

/* ------------------------------------------------------------------ */
/* Persistance                                                          */
/* ------------------------------------------------------------------ */

pub async fn load_tokens(storage: &Storage, user_id: &str) -> Vec<McpTokenRecord> {
    let Some(value) = storage.read_json(&storage::mcp_tokens_key(user_id)).await else {
        return Vec::new();
    };
    serde_json::from_value::<McpTokenFile>(value)
        .map(|file| file.tokens)
        .unwrap_or_default()
}

async fn write_tokens(
    storage: &Storage,
    user_id: &str,
    tokens: &[McpTokenRecord],
) -> Result<(), String> {
    let key = storage::mcp_tokens_key(user_id);
    if tokens.is_empty() {
        return storage.delete_object(&key).await;
    }
    let file = McpTokenFile {
        version: 1,
        tokens: tokens.to_vec(),
    };
    let value = serde_json::to_value(file).map_err(|err| err.to_string())?;
    storage.write_json(&key, &value).await
}

/// Crée un jeton et renvoie son enregistrement et le secret en clair, une seule
/// fois. L'enregistrement est écrit avant l'index ; si l'index échoue, le jeton
/// est retiré pour ne pas laisser un secret inutilisable dans le compte.
pub async fn create_token(
    storage: &Storage,
    user_id: &str,
    label: &str,
) -> Result<(McpTokenRecord, String), String> {
    let label = label.trim();
    if label.is_empty() {
        return Err("Libellé requis.".to_string());
    }
    if label.chars().count() > MAX_LABEL_CHARS {
        return Err(format!(
            "Le libellé ne peut pas dépasser {MAX_LABEL_CHARS} caractères."
        ));
    }
    let mut tokens = load_tokens(storage, user_id).await;
    if tokens.len() >= MAX_TOKENS {
        return Err(format!(
            "Un compte ne peut pas avoir plus de {MAX_TOKENS} jetons actifs."
        ));
    }
    let secret = generate_secret();
    let record = McpTokenRecord {
        id: uuid::Uuid::new_v4().to_string(),
        label: label.to_string(),
        hash: hash_secret(&secret),
        created_at: now_iso(),
        last_used_at: None,
    };
    tokens.push(record.clone());
    write_tokens(storage, user_id, &tokens).await?;

    let index = TokenIndex {
        user_id: user_id.to_string(),
        token_id: record.id.clone(),
    };
    let index_value = serde_json::to_value(index).map_err(|err| err.to_string())?;
    if let Err(err) = storage
        .write_json(&storage::mcp_token_index_key(&record.hash), &index_value)
        .await
    {
        tokens.retain(|token| token.id != record.id);
        let _ = write_tokens(storage, user_id, &tokens).await;
        return Err(format!("Création du jeton impossible : {err}"));
    }
    Ok((record, secret))
}

pub async fn revoke_token(storage: &Storage, user_id: &str, token_id: &str) -> Result<(), String> {
    let mut tokens = load_tokens(storage, user_id).await;
    let Some(position) = tokens.iter().position(|token| token.id == token_id) else {
        return Err("Jeton introuvable.".to_string());
    };
    let record = tokens.remove(position);
    write_tokens(storage, user_id, &tokens).await?;
    let _ = storage
        .delete_object(&storage::mcp_token_index_key(&record.hash))
        .await;
    Ok(())
}

/// Résout un secret vers son compte et son enregistrement. Ne révèle jamais
/// lequel des cas (inconnu, révoqué, orphelin) a fait échouer la résolution.
pub async fn resolve_token(storage: &Storage, secret: &str) -> Option<(String, McpTokenRecord)> {
    if !is_valid_token_format(secret) {
        return None;
    }
    let hash = hash_secret(secret);
    let value = storage
        .read_json(&storage::mcp_token_index_key(&hash))
        .await?;
    let index: TokenIndex = serde_json::from_value(value).ok()?;
    let tokens = load_tokens(storage, &index.user_id).await;
    let record = tokens
        .into_iter()
        .find(|token| token.id == index.token_id)?;
    if record.hash != hash {
        return None;
    }
    Some((index.user_id, record))
}

/// Vrai si `lastUsedAt` est absent ou vieux d'au moins une heure : la métadonnée
/// est rafraîchie au plus une fois par heure pour éviter une écriture S3 par
/// appel d'outil.
pub fn should_touch_last_used(last_used_at: Option<&str>, now: DateTime<Utc>) -> bool {
    let Some(raw) = last_used_at else {
        return true;
    };
    let Ok(parsed) = DateTime::parse_from_rfc3339(raw) else {
        return true;
    };
    now.signed_duration_since(parsed.with_timezone(&Utc))
        .num_seconds()
        >= LAST_USED_INTERVAL_SECONDS
}

pub async fn touch_last_used(storage: &Storage, user_id: &str, token_id: &str) {
    let mut tokens = load_tokens(storage, user_id).await;
    let Some(record) = tokens.iter_mut().find(|token| token.id == token_id) else {
        return;
    };
    if !should_touch_last_used(record.last_used_at.as_deref(), Utc::now()) {
        return;
    }
    record.last_used_at = Some(now_iso());
    if let Err(err) = write_tokens(storage, user_id, &tokens).await {
        warn!("mise à jour de la dernière utilisation MCP impossible : {err}");
    }
}

/* ------------------------------------------------------------------ */
/* Limitation de débit                                                  */
/* ------------------------------------------------------------------ */

pub struct McpLimiter {
    limit: AtomicU64,
    windows: Mutex<HashMap<String, VecDeque<Instant>>>,
    rejected: AtomicU64,
}

impl McpLimiter {
    pub fn new(limit_per_minute: usize) -> McpLimiter {
        McpLimiter {
            limit: AtomicU64::new(limit_per_minute as u64),
            windows: Mutex::new(HashMap::new()),
            rejected: AtomicU64::new(0),
        }
    }

    #[cfg(test)]
    pub fn set_limit(&self, limit_per_minute: usize) {
        self.limit.store(limit_per_minute as u64, Ordering::Relaxed);
        self.windows
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clear();
    }

    /// Vérifie la fenêtre du jeton. En cas de dépassement, renvoie le nombre de
    /// secondes à attendre avant de réessayer.
    pub fn check(&self, token_id: &str) -> Result<(), u64> {
        let limit = self.limit.load(Ordering::Relaxed);
        if limit == 0 {
            return Ok(());
        }
        let limit = limit as usize;
        let now = Instant::now();
        let mut windows = self
            .windows
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let window = windows.entry(token_id.to_string()).or_default();
        while let Some(front) = window.front() {
            if now.duration_since(*front) >= RATE_WINDOW {
                window.pop_front();
            } else {
                break;
            }
        }
        if window.len() >= limit {
            self.rejected.fetch_add(1, Ordering::Relaxed);
            let wait = RATE_WINDOW
                .saturating_sub(now.duration_since(*window.front().expect("non vide")))
                .as_secs()
                .max(1);
            return Err(wait);
        }
        window.push_back(now);
        // Les jetons inactifs ne doivent pas faire grossir la table indéfiniment.
        if windows.len() > 1024 {
            windows.retain(|_, entries| {
                entries
                    .back()
                    .is_some_and(|last| now.duration_since(*last) < RATE_WINDOW)
            });
        }
        Ok(())
    }

    pub fn rejected_count(&self) -> u64 {
        self.rejected.load(Ordering::Relaxed)
    }
}

/* ------------------------------------------------------------------ */
/* Middleware                                                           */
/* ------------------------------------------------------------------ */

fn unauthorized() -> Response {
    let mut response = (StatusCode::UNAUTHORIZED, "Jeton MCP requis.").into_response();
    response.headers_mut().insert(
        header::WWW_AUTHENTICATE,
        HeaderValue::from_static("Bearer realm=\"docdoc-mcp\""),
    );
    response
}

fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, "Origine non autorisée.").into_response()
}

fn bearer_token(headers: &axum::http::HeaderMap) -> Option<String> {
    let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = value.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("Bearer") {
        return None;
    }
    let token = token.trim();
    if token.is_empty() {
        return None;
    }
    Some(token.to_string())
}

fn origin_allowed(state: &AppState, headers: &axum::http::HeaderMap) -> bool {
    let Some(origin) = headers
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok())
    else {
        return true;
    };
    state.config.mcp_allowed_origins.is_empty()
        || state
            .config
            .mcp_allowed_origins
            .iter()
            .any(|allowed| allowed == origin)
}

/// Authentifie une requête `/mcp`, applique la limite de débit et transmet
/// `McpAuth` aux outils. Les erreurs sont volontairement indistinctes.
pub async fn mcp_auth(State(state): State<AppState>, request: Request, next: Next) -> Response {
    if !state.config.mcp_enabled {
        return StatusCode::NOT_FOUND.into_response();
    }
    if !origin_allowed(&state, request.headers()) {
        return forbidden();
    }
    let Some(secret) = bearer_token(request.headers()) else {
        return unauthorized();
    };
    let Some((user_id, record)) = resolve_token(&state.storage, &secret).await else {
        info!("mcp.auth motif=refusé");
        return unauthorized();
    };
    if let Err(wait) = state.mcp_limiter.check(&record.id) {
        let mut response = (
            StatusCode::TOO_MANY_REQUESTS,
            "Trop de requêtes MCP ; réessayez plus tard.",
        )
            .into_response();
        response.headers_mut().insert(
            header::RETRY_AFTER,
            HeaderValue::from_str(&wait.to_string()).unwrap_or(HeaderValue::from_static("60")),
        );
        return response;
    }
    let Some(account) = accounts::get_account(&state.storage, &user_id).await else {
        return unauthorized();
    };
    let auth = McpAuth {
        user_id,
        token_id: record.id.clone(),
        email: account.email,
    };
    let storage = state.storage.clone();
    let user_id = auth.user_id.clone();
    let token_id = auth.token_id.clone();
    tokio::spawn(async move {
        touch_last_used(&storage, &user_id, &token_id).await;
    });
    let mut request = request;
    request.extensions_mut().insert(auth);
    next.run(request).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_random_and_well_formed() {
        let first = generate_secret();
        let second = generate_secret();
        assert_ne!(first, second);
        assert!(is_valid_token_format(&first));
        assert!(!is_valid_token_format("docdoc_mcp_"));
        assert!(!is_valid_token_format("docdoc_mcp_é"));
        assert!(!is_valid_token_format(&first[..first.len() - 1]));
    }

    #[test]
    fn hash_is_stable_and_hides_the_secret() {
        let secret = generate_secret();
        let hash = hash_secret(&secret);
        assert_eq!(hash, hash_secret(&secret));
        assert_eq!(hash.len(), 64);
        assert!(!hash.contains(&secret));
    }

    #[test]
    fn last_used_is_touched_at_most_hourly() {
        let now = Utc::now();
        assert!(should_touch_last_used(None, now));
        let recent =
            (now - chrono::Duration::minutes(10)).to_rfc3339_opts(SecondsFormat::Secs, true);
        assert!(!should_touch_last_used(Some(&recent), now));
        let old = (now - chrono::Duration::minutes(61)).to_rfc3339_opts(SecondsFormat::Secs, true);
        assert!(should_touch_last_used(Some(&old), now));
        assert!(should_touch_last_used(Some("pas une date"), now));
    }

    #[test]
    fn limiter_blocks_and_recovers() {
        let limiter = McpLimiter::new(2);
        assert!(limiter.check("a").is_ok());
        assert!(limiter.check("a").is_ok());
        assert!(limiter.check("a").is_err());
        assert!(limiter.check("b").is_ok());
        assert_eq!(limiter.rejected_count(), 1);
        let unlimited = McpLimiter::new(0);
        for _ in 0..10 {
            assert!(unlimited.check("a").is_ok());
        }
    }

    #[tokio::test]
    async fn token_lifecycle_is_scoped_to_the_account() {
        let storage = Storage::memory();
        let (record, secret) = create_token(&storage, "user-a", "Agent A").await.unwrap();
        assert_eq!(record.label, "Agent A");
        let stored = storage
            .read_json(&storage::mcp_tokens_key("user-a"))
            .await
            .unwrap();
        assert!(!stored.to_string().contains(&secret));
        let (user_id, resolved) = resolve_token(&storage, &secret).await.unwrap();
        assert_eq!(user_id, "user-a");
        assert_eq!(resolved.id, record.id);
        assert!(resolve_token(&storage, "docdoc_mcp_inconnu")
            .await
            .is_none());
        revoke_token(&storage, "user-a", &record.id).await.unwrap();
        assert!(resolve_token(&storage, &secret).await.is_none());
        assert!(storage
            .read_json(&storage::mcp_token_index_key(&record.hash))
            .await
            .is_none());
    }

    #[tokio::test]
    async fn token_creation_enforces_label_and_limit() {
        let storage = Storage::memory();
        assert!(create_token(&storage, "u", "  ").await.is_err());
        assert!(create_token(&storage, "u", &"x".repeat(61)).await.is_err());
        for index in 0..MAX_TOKENS {
            create_token(&storage, "u", &format!("jeton {index}"))
                .await
                .unwrap();
        }
        assert!(create_token(&storage, "u", "onzième").await.is_err());
    }
}
