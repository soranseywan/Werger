use crate::core::cache::{CachedEntry, TranslationCache};
use crate::core::config::{AppConfig, ProviderKind, TranslationTone};
use crate::core::detect::detect_lang_hint;
use crate::core::languages::{display_name_for_prompt, normalize_lang_code};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::{Duration, Instant};
use thiserror::Error;
use tokio::sync::Mutex;

#[derive(Debug, Error)]
pub enum TranslateError {
    #[error("متن خالی است.")]
    EmptyInput,
    #[error("کلید API برای این موتور ترجمه تنظیم نشده است.")]
    MissingApiKey,
    #[error("خطای ارتباط با سرور ترجمه: {0}")]
    Network(#[from] reqwest::Error),
    #[error("خطا در پردازش پاسخ ترجمه: {0}")]
    Parse(String),
    #[error("سرویس ترجمه خطا برگرداند ({status}): {message}")]
    Api { status: u16, message: String },
}

/// Which smart dual-mode rule was applied.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SmartMode {
    /// Selected/typed text was foreign -> translated INTO `native_lang`.
    ToNative,
    /// Selected/typed text was in `native_lang` -> translated INTO `target_lang`.
    FromNative,
    /// User explicitly picked source/target manually in popup.
    Manual,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslateRequest {
    pub text: String,
    /// `"auto"` for smart dual-mode, or an explicit ISO language code.
    pub source_lang: String,
    /// `"auto"` for smart dual-mode, or an explicit ISO language code.
    pub target_lang: String,
    /// Optional tone override.
    pub tone: Option<TranslationTone>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslateResponse {
    pub translated_text: String,
    pub detected_source_lang: String,
    pub target_lang: String,
    pub mode: SmartMode,
    pub provider: String,
    pub latency_ms: u64,
    pub from_cache: bool,
    pub should_auto_replace: bool,
}

#[derive(Debug, Clone)]
pub struct RawTranslation {
    pub translated_text: String,
    pub detected_source_lang: String,
}

#[derive(Clone)]
pub struct TranslatorEngine {
    http: Client,
    cache: Arc<Mutex<TranslationCache>>,
}

impl Default for TranslatorEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl TranslatorEngine {
    pub fn new() -> Self {
        let http = Client::builder()
            .timeout(Duration::from_secs(12))
            .connect_timeout(Duration::from_secs(5))
            .tcp_nodelay(true)
            .pool_idle_timeout(Duration::from_secs(90))
            .pool_max_idle_per_host(4)
            .build()
            .expect("failed to initialize HTTP client");

        Self {
            http,
            cache: Arc::new(Mutex::new(TranslationCache::new(256))),
        }
    }

    /// Pre-warms DNS/TLS connection pool in the background so the first translation feels instant.
    pub async fn warm_up(&self, provider: &ProviderKind) {
        if *provider == ProviderKind::GoogleFree {
            let _ = self
                .http
                .head("https://translate.google.com/generate_204")
                .timeout(Duration::from_secs(3))
                .send()
                .await;
        }
    }

    pub async fn clear_cache(&self) {
        self.cache.lock().await.clear();
    }

    /// Chooses provisional target language from instant local heuristic.
    pub fn choose_provisional_target(text: &str, cfg: &AppConfig) -> (String, SmartMode) {
        let native = normalize_lang_code(&cfg.native_lang);
        let write_target = normalize_lang_code(&cfg.target_lang);

        if let Some(hint) = detect_lang_hint(text) {
            if normalize_lang_code(hint) == native {
                return (write_target, SmartMode::FromNative);
            }
        }
        (native, SmartMode::ToNative)
    }

    /// Determines the final smart target language given an authoritative detected source.
    pub fn resolve_smart_mode(detected_source: &str, cfg: &AppConfig) -> (String, SmartMode) {
        let src = normalize_lang_code(detected_source);
        let native = normalize_lang_code(&cfg.native_lang);
        let write_target = normalize_lang_code(&cfg.target_lang);

        if src == native {
            let target = if write_target == native {
                "en".to_string()
            } else {
                write_target
            };
            (target, SmartMode::FromNative)
        } else {
            (native, SmartMode::ToNative)
        }
    }

    pub async fn translate(
        &self,
        req: TranslateRequest,
        cfg: &AppConfig,
    ) -> Result<TranslateResponse, TranslateError> {
        let text = req.text.trim();
        if text.is_empty() {
            return Err(TranslateError::EmptyInput);
        }

        let started = Instant::now();
        let tone = req.tone.unwrap_or_else(|| cfg.tone.clone());
        let tone_key = format!("{tone:?}");
        let provider_key = match cfg.provider {
            ProviderKind::GoogleFree => "google_free",
            ProviderKind::Gemini => "gemini",
            ProviderKind::OpenaiCompatible => "openai_compatible",
            ProviderKind::Openrouter => "openrouter",
        };
        let router_cache_key = (cfg.provider == ProviderKind::Openrouter)
            .then(|| format!("{provider_key}:{}", cfg.openrouter_model.trim()));
        let cache_provider_key = router_cache_key.as_deref().unwrap_or(provider_key);

        let manual_target = req.target_lang != "auto" && !req.target_lang.trim().is_empty();
        let source_param = if req.source_lang.trim().is_empty() {
            "auto".to_string()
        } else {
            normalize_lang_code(&req.source_lang)
        };

        if manual_target {
            let target = normalize_lang_code(&req.target_lang);
            let cache_key = TranslationCache::make_key(cache_provider_key, &source_param, &target, &tone_key, text);
            if let Some(hit) = self.cache.lock().await.get(&cache_key) {
                let mode = if normalize_lang_code(&hit.detected_source_lang) == normalize_lang_code(&cfg.native_lang)
                    && target != normalize_lang_code(&cfg.native_lang)
                {
                    SmartMode::FromNative
                } else {
                    SmartMode::Manual
                };
                return Ok(TranslateResponse {
                    translated_text: hit.translated_text,
                    detected_source_lang: hit.detected_source_lang,
                    target_lang: target,
                    mode: mode.clone(),
                    provider: hit.provider_name,
                    latency_ms: started.elapsed().as_millis() as u64,
                    from_cache: true,
                    should_auto_replace: false,
                });
            }

            let raw = self.dispatch_provider(text, &source_param, &target, &tone, cfg).await?;
            let detected = normalize_lang_code(&raw.detected_source_lang);
            self.cache.lock().await.insert(
                cache_key,
                CachedEntry {
                    translated_text: raw.translated_text.clone(),
                    detected_source_lang: detected.clone(),
                    provider_name: provider_key.to_string(),
                },
            );

            return Ok(TranslateResponse {
                translated_text: raw.translated_text,
                detected_source_lang: detected,
                target_lang: target,
                mode: SmartMode::Manual,
                provider: provider_key.to_string(),
                latency_ms: started.elapsed().as_millis() as u64,
                from_cache: false,
                should_auto_replace: false,
            });
        }

        // Smart Dual-Mode:
        // Step 1: Predict target locally in <1µs for a single round-trip in ~95%+ of cases.
        let (provisional_target, provisional_mode) = Self::choose_provisional_target(text, cfg);
        let cache_key = TranslationCache::make_key(cache_provider_key, "auto", &provisional_target, &tone_key, text);

        let cached = self.cache.lock().await.get(&cache_key);
        let (mut raw, mut from_cache) = match cached {
            Some(hit) => (
                RawTranslation {
                    translated_text: hit.translated_text,
                    detected_source_lang: hit.detected_source_lang,
                },
                true,
            ),
            None => {
                let res = self
                    .dispatch_provider(text, "auto", &provisional_target, &tone, cfg)
                    .await?;
                self.cache.lock().await.insert(
                    cache_key,
                    CachedEntry {
                        translated_text: res.translated_text.clone(),
                        detected_source_lang: res.detected_source_lang.clone(),
                        provider_name: provider_key.to_string(),
                    },
                );
                (res, false)
            }
        };

        // Step 2: Double-check against the provider's authoritative detected language.
        let detected = normalize_lang_code(&raw.detected_source_lang);
        let (expected_target, final_mode) = Self::resolve_smart_mode(&detected, cfg);

        let final_target = if expected_target != provisional_target && detected != "auto" {
            // Heuristic disagreed (e.g., Arabic text or mixed sentence) -> re-translate cleanly.
            let retry_key = TranslationCache::make_key(cache_provider_key, &detected, &expected_target, &tone_key, text);
            let cached = self.cache.lock().await.get(&retry_key);
            if let Some(hit) = cached {
                raw = RawTranslation {
                    translated_text: hit.translated_text,
                    detected_source_lang: hit.detected_source_lang,
                };
                from_cache = true;
            } else {
                let corrected = self
                    .dispatch_provider(text, &detected, &expected_target, &tone, cfg)
                    .await?;
                self.cache.lock().await.insert(
                    retry_key,
                    CachedEntry {
                        translated_text: corrected.translated_text.clone(),
                        detected_source_lang: detected.clone(),
                        provider_name: provider_key.to_string(),
                    },
                );
                raw = corrected;
                from_cache = false;
            }
            expected_target
        } else {
            let _ = provisional_mode;
            provisional_target
        };

        let should_auto_replace = cfg.enable_replace_action
            && cfg.auto_replace_when_native
            && final_mode == SmartMode::FromNative;

        Ok(TranslateResponse {
            translated_text: raw.translated_text,
            detected_source_lang: detected,
            target_lang: final_target,
            mode: final_mode,
            provider: provider_key.to_string(),
            latency_ms: started.elapsed().as_millis() as u64,
            from_cache,
            should_auto_replace,
        })
    }

    async fn dispatch_provider(
        &self,
        text: &str,
        source_lang: &str,
        target_lang: &str,
        tone: &TranslationTone,
        cfg: &AppConfig,
    ) -> Result<RawTranslation, TranslateError> {
        match cfg.provider {
            ProviderKind::GoogleFree => self.translate_google_free(text, source_lang, target_lang).await,
            ProviderKind::Gemini => self.translate_gemini(text, source_lang, target_lang, tone, cfg).await,
            ProviderKind::OpenaiCompatible | ProviderKind::Openrouter => {
                self.translate_openai_compat(text, source_lang, target_lang, tone, cfg)
                    .await
            }
        }
    }

    /// Free multi-endpoint translation chain supporting 130+ languages including
    /// Persian (`fa`), Kurdish Sorani (`ckb`), and Kurdish Kurmanji (`ku`).
    /// Falls back automatically on HTTP 429 / 302 / 5xx to prevent rate-limit errors.
    async fn translate_google_free(
        &self,
        text: &str,
        source_lang: &str,
        target_lang: &str,
    ) -> Result<RawTranslation, TranslateError> {
        let sl = if source_lang == "auto" { "auto" } else { source_lang };
        let android_ua = "AndroidTranslate/5.3.0.RC02.130475354-53000263 5.1 phone TRANSLATE_OPM5_TEST_1";
        let gtrans_ua = "GoogleTranslate/6.29.59279 (Linux; U; Android 11;)";
        let chrome_ua = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

        let mut last_status = 0u16;
        let mut was_rate_limited = false;

        // 1. Primary: Google Translate POST client=at&dj=1 (clean JSON, handles long text, resilient to 429)
        let post_body = format!(
            "sl={}&tl={}&q={}",
            urlencoding::encode(sl),
            urlencoding::encode(target_lang),
            urlencoding::encode(text)
        );
        match self
            .http
            .post("https://translate.google.com/translate_a/single?client=at&dt=t&dj=1")
            .header("User-Agent", android_ua)
            .header("Content-Type", "application/x-www-form-urlencoded;charset=UTF-8")
            .body(post_body)
            .send()
            .await
        {
            Ok(resp) if resp.status().is_success() => {
                if let Ok(body) = resp.text().await {
                    if let Ok(parsed) = parse_google_dj_response(&body, source_lang) {
                        return Ok(parsed);
                    }
                }
            }
            Ok(resp) => {
                last_status = resp.status().as_u16();
                was_rate_limited |= last_status == 429 || last_status == 302;
            }
            Err(_) => {}
        }

        // 2. Fallback endpoints (client=it, client=at GET, client=gtx GET)
        let get_candidates = [
            (
                format!(
                    "https://translate.googleapis.com/translate_a/single?client=it&dt=t&sl={}&tl={}&q={}",
                    urlencoding::encode(sl),
                    urlencoding::encode(target_lang),
                    urlencoding::encode(text)
                ),
                gtrans_ua,
            ),
            (
                format!(
                    "https://translate.googleapis.com/translate_a/single?client=at&dt=t&sl={}&tl={}&q={}",
                    urlencoding::encode(sl),
                    urlencoding::encode(target_lang),
                    urlencoding::encode(text)
                ),
                gtrans_ua,
            ),
            (
                format!(
                    "https://translate.googleapis.com/translate_a/single?client=gtx&dt=t&sl={}&tl={}&q={}",
                    urlencoding::encode(sl),
                    urlencoding::encode(target_lang),
                    urlencoding::encode(text)
                ),
                chrome_ua,
            ),
        ];

        for (url, ua) in get_candidates {
            match self.http.get(&url).header("User-Agent", ua).send().await {
                Ok(resp) if resp.status().is_success() => {
                    if let Ok(body) = resp.text().await {
                        if let Ok(parsed) = parse_google_gtx_response(&body, source_lang) {
                            return Ok(parsed);
                        }
                    }
                }
                Ok(resp) => {
                    last_status = resp.status().as_u16();
                    was_rate_limited |= last_status == 429 || last_status == 302;
                }
                Err(_) => {}
            }
        }

        // 3. Last resort fallback: MyMemory (requires concrete source lang when known)
        if sl != "auto" && text.chars().count() <= 480 {
            let mm_url = format!(
                "https://api.mymemory.translated.net/get?q={}&langpair={}|{}",
                urlencoding::encode(text),
                urlencoding::encode(sl),
                urlencoding::encode(target_lang)
            );
            if let Ok(resp) = self.http.get(&mm_url).header("User-Agent", chrome_ua).send().await {
                if resp.status().is_success() {
                    if let Ok(body) = resp.text().await {
                        if let Ok(parsed) = parse_mymemory_response(&body, source_lang) {
                            return Ok(parsed);
                        }
                    }
                }
            }
        }

        if was_rate_limited {
            return Err(TranslateError::Api {
                status: 429,
                message: "محدودیت موقت سرویس رایگان گوگل (429). چند ثانیه صبر کنید یا در تنظیمات کلید رایگان Gemini/Groq را وارد کنید.".to_string(),
            });
        }

        let message = "پاسخ معتبری از سرویس ترجمه دریافت نشد.".to_string();
        if last_status == 0 {
            return Err(TranslateError::Parse(message));
        }
        Err(TranslateError::Api { status: last_status, message })
    }

    /// Google Gemini API (e.g. `gemini-2.5-flash-lite`) — ultra-high accuracy for Persian & Kurdish.
    async fn translate_gemini(
        &self,
        text: &str,
        source_lang: &str,
        target_lang: &str,
        tone: &TranslationTone,
        cfg: &AppConfig,
    ) -> Result<RawTranslation, TranslateError> {
        let key = cfg.gemini_api_key.trim();
        if key.is_empty() {
            return Err(TranslateError::MissingApiKey);
        }

        let model = if cfg.gemini_model.trim().is_empty() {
            "gemini-2.5-flash-lite"
        } else {
            cfg.gemini_model.trim()
        };

        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            urlencoding::encode(model),
            urlencoding::encode(key)
        );

        let system_prompt = build_ai_prompt(source_lang, target_lang, tone);
        let payload = json!({
            "systemInstruction": {
                "parts": [{ "text": system_prompt }]
            },
            "contents": [{
                "role": "user",
                "parts": [{ "text": text }]
            }],
            "generationConfig": {
                "temperature": 0.2,
                "responseMimeType": "application/json"
            }
        });

        let resp = self.http.post(&url).json(&payload).send().await?;
        let status = resp.status();
        let body = resp.text().await?;
        if !status.is_success() {
            return Err(TranslateError::Api {
                status: status.as_u16(),
                message: body.chars().take(240).collect(),
            });
        }

        let val: Value = serde_json::from_str(&body)
            .map_err(|e| TranslateError::Parse(format!("invalid Gemini JSON: {e}")))?;

        let raw_text = val
            .pointer("/candidates/0/content/parts/0/text")
            .and_then(|v| v.as_str())
            .ok_or_else(|| TranslateError::Parse("missing Gemini candidate text".to_string()))?;

        parse_ai_json_response(raw_text, source_lang)
    }

    /// OpenAI-compatible API (Groq, OpenRouter, DeepSeek, OpenAI, or local Ollama).
    async fn translate_openai_compat(
        &self,
        text: &str,
        source_lang: &str,
        target_lang: &str,
        tone: &TranslationTone,
        cfg: &AppConfig,
    ) -> Result<RawTranslation, TranslateError> {
        let (base, key, model, default_model) = if cfg.provider == ProviderKind::Openrouter {
            (
                "https://openrouter.ai/api/v1",
                cfg.openrouter_api_key.trim(),
                cfg.openrouter_model.trim(),
                "openrouter/auto",
            )
        } else {
            (
                cfg.openai_base_url.trim().trim_end_matches('/'),
                cfg.openai_api_key.trim(),
                cfg.openai_model.trim(),
                "llama-3.3-70b-versatile",
            )
        };
        let is_local = base.contains("localhost") || base.contains("127.0.0.1");
        if key.is_empty() && !is_local {
            return Err(TranslateError::MissingApiKey);
        }

        let url = format!("{base}/chat/completions");
        let model = if model.is_empty() { default_model } else { model };

        let system_prompt = build_ai_prompt(source_lang, target_lang, tone);
        let payload = json!({
            "model": model,
            "temperature": 0.2,
            "messages": [
                { "role": "system", "content": system_prompt },
                { "role": "user", "content": text }
            ]
        });

        let mut req = self.http.post(&url).json(&payload);
        if !key.is_empty() {
            req = req.bearer_auth(key);
        }

        let resp = req.send().await?;
        let status = resp.status();
        let body = resp.text().await?;
        if !status.is_success() {
            return Err(TranslateError::Api {
                status: status.as_u16(),
                message: body.chars().take(240).collect(),
            });
        }

        let val: Value = serde_json::from_str(&body)
            .map_err(|e| TranslateError::Parse(format!("invalid OpenAI-compat JSON: {e}")))?;

        let raw_text = val
            .pointer("/choices/0/message/content")
            .and_then(|v| v.as_str())
            .ok_or_else(|| TranslateError::Parse("missing choices[0].message.content".to_string()))?;

        parse_ai_json_response(raw_text, source_lang)
    }
}

fn build_ai_prompt(source_lang: &str, target_lang: &str, tone: &TranslationTone) -> String {
    let target_name = display_name_for_prompt(target_lang);
    let source_clause = if source_lang == "auto" {
        "Detect the source language automatically.".to_string()
    } else {
        format!(
            "The source language is {} ({source_lang}).",
            display_name_for_prompt(source_lang)
        )
    };
    let tone_clause = match tone {
        TranslationTone::Natural => "Use natural, idiomatic, fluent phrasing.",
        TranslationTone::Formal => "Use polite, polished, formal language.",
        TranslationTone::Casual => "Use friendly, everyday conversational language.",
        TranslationTone::Technical => "Preserve technical/programming terminology accurately.",
    };

    format!(
        "You are an expert translator. {source_clause} \
         Translate the user's text into {target_name} ({target_lang}). {tone_clause} \
         Preserve formatting, line breaks, emojis, and code snippets. \
         Respond ONLY with a valid JSON object matching exactly: \
         {{\"detected_lang\":\"<iso-code>\",\"translation\":\"<translated text>\"}}"
    )
}

/// Parses Google's `client=at&dj=1` JSON object format (`sentences[].trans`, `src`).
pub fn parse_google_dj_response(body: &str, fallback_source: &str) -> Result<RawTranslation, TranslateError> {
    let val: Value = serde_json::from_str(body)
        .map_err(|e| TranslateError::Parse(format!("invalid Google dj=1 JSON: {e}")))?;

    let mut translated = String::new();
    if let Some(sentences) = val.get("sentences").and_then(|v| v.as_array()) {
        for s in sentences {
            if let Some(part) = s.get("trans").and_then(|v| v.as_str()) {
                translated.push_str(part);
            }
        }
    }

    if translated.is_empty() {
        return Err(TranslateError::Parse("empty dj=1 translation".to_string()));
    }

    let detected = val
        .get("src")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback_source);

    Ok(RawTranslation {
        translated_text: translated,
        detected_source_lang: normalize_lang_code(detected),
    })
}

/// Parses MyMemory JSON response, strictly rejecting quota-exhausted warnings.
pub fn parse_mymemory_response(body: &str, fallback_source: &str) -> Result<RawTranslation, TranslateError> {
    let val: Value = serde_json::from_str(body)
        .map_err(|e| TranslateError::Parse(format!("invalid MyMemory JSON: {e}")))?;

    if val.get("responseStatus").and_then(|v| v.as_u64()) != Some(200) {
        return Err(TranslateError::Api {
            status: 429,
            message: "MyMemory quota exceeded".to_string(),
        });
    }

    let translated = val
        .pointer("/responseData/translatedText")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    if translated.is_empty() || translated.contains("MYMEMORY WARNING") {
        return Err(TranslateError::Parse("invalid MyMemory output".to_string()));
    }

    Ok(RawTranslation {
        translated_text: translated,
        detected_source_lang: normalize_lang_code(fallback_source),
    })
}

/// Parses Google's `translate_a/single?client=gtx` nested array format.
pub fn parse_google_gtx_response(body: &str, fallback_source: &str) -> Result<RawTranslation, TranslateError> {
    let val: Value = serde_json::from_str(body)
        .map_err(|e| TranslateError::Parse(format!("invalid Google Translate JSON: {e}")))?;

    let mut translated = String::new();
    if let Some(segments) = val.get(0).and_then(|v| v.as_array()) {
        for seg in segments {
            if let Some(part) = seg.get(0).and_then(|v| v.as_str()) {
                translated.push_str(part);
            }
        }
    }

    if translated.is_empty() {
        return Err(TranslateError::Parse("empty translation payload".to_string()));
    }

    let detected = val
        .get(2)
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback_source)
        .to_string();

    Ok(RawTranslation {
        translated_text: translated,
        detected_source_lang: normalize_lang_code(&detected),
    })
}

/// Parses JSON `{ "detected_lang": "...", "translation": "..." }` from AI providers,
/// tolerating optional ```json markdown fences or plain text fallback.
pub fn parse_ai_json_response(raw: &str, fallback_source: &str) -> Result<RawTranslation, TranslateError> {
    let cleaned = raw
        .trim()
        .strip_prefix("```json")
        .or_else(|| raw.trim().strip_prefix("```"))
        .unwrap_or(raw.trim());
    let cleaned = cleaned.strip_suffix("```").unwrap_or(cleaned).trim();

    if let Ok(val) = serde_json::from_str::<Value>(cleaned) {
        if let Some(translation) = val.get("translation").and_then(|v| v.as_str()) {
            let detected = val
                .get("detected_lang")
                .and_then(|v| v.as_str())
                .unwrap_or(fallback_source);
            return Ok(RawTranslation {
                translated_text: translation.to_string(),
                detected_source_lang: normalize_lang_code(detected),
            });
        }
    }

    // Fallback if model replied directly with translated text
    Ok(RawTranslation {
        translated_text: cleaned.to_string(),
        detected_source_lang: normalize_lang_code(fallback_source),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn openrouter_requires_its_own_key() {
        let config = AppConfig {
            provider: ProviderKind::Openrouter,
            openai_api_key: "other-provider-key".to_string(),
            ..AppConfig::default()
        };
        let request = TranslateRequest {
            text: "Hello".to_string(),
            source_lang: "en".to_string(),
            target_lang: "fa".to_string(),
            tone: None,
        };
        let result = TranslatorEngine::new().translate(request, &config).await;
        assert!(matches!(result, Err(TranslateError::MissingApiKey)));
    }

    #[tokio::test]
    async fn smart_cache_miss_returns_and_reuses_translation() {
        use std::io::{BufRead, BufReader, Read, Write};
        use std::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut connection, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(&mut connection);
            let mut length = 0;
            loop {
                let mut header = String::new();
                if reader.read_line(&mut header).unwrap() == 0 || header == "\r\n" {
                    break;
                }
                if let Some(length_header) = header.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = length_header.trim().parse().unwrap();
                }
            }
            reader.read_exact(&mut vec![0; length]).unwrap();
            let body = json!({
                "choices": [{ "message": { "content": "{\"detected_lang\":\"fa\",\"translation\":\"Hello\"}" } }]
            }).to_string();
            write!(connection, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
        });

        let config = AppConfig {
            provider: ProviderKind::OpenaiCompatible,
            openai_base_url: format!("http://{address}"),
            native_lang: "fa".to_string(),
            target_lang: "en".to_string(),
            ..AppConfig::default()
        };
        let request = TranslateRequest {
            text: "سلام خوبی؟".to_string(),
            source_lang: "auto".to_string(),
            target_lang: "auto".to_string(),
            tone: None,
        };
        let engine = TranslatorEngine::new();
        let first = tokio::time::timeout(Duration::from_secs(3), engine.translate(request.clone(), &config))
            .await.expect("cache miss must complete").unwrap();
        assert_eq!(first.translated_text, "Hello");
        assert!(!first.from_cache);
        server.join().unwrap();
        let second = engine.translate(request, &config).await.unwrap();
        assert!(second.from_cache);
    }

    #[test]
    fn parses_google_dj_json_response() {
        let sample = r#"{"sentences":[{"trans":"Hello, "},{"trans":"friend!"}],"src":"fa"}"#;
        let out = parse_google_dj_response(sample, "auto").expect("should parse dj=1");
        assert_eq!(out.translated_text, "Hello, friend!");
        assert_eq!(out.detected_source_lang, "fa");
    }

    #[test]
    fn rejects_mymemory_quota_warning() {
        let sample = r#"{"responseData":{"translatedText":"MYMEMORY WARNING: YOU USED ALL"},"responseStatus":429}"#;
        assert!(parse_mymemory_response(sample, "en").is_err());
    }

    #[test]
    fn parses_google_gtx_multisegment_and_detected_lang() {
        let sample = r#"[
            [["Hello, ","سلام، ",null,null,10],["how are you?","حالت چطوره؟",null,null,10]],
            null,
            "fa",
            null,null,null,0.99
        ]"#;
        let out = parse_google_gtx_response(sample, "auto").expect("should parse");
        assert_eq!(out.translated_text, "Hello, how are you?");
        assert_eq!(out.detected_source_lang, "fa");
    }

    #[test]
    fn parses_ai_json_with_code_fences() {
        let sample = "```json\n{\"detected_lang\":\"ckb\",\"translation\":\"Hello, my friend!\"}\n```";
        let out = parse_ai_json_response(sample, "auto").expect("should parse");
        assert_eq!(out.detected_source_lang, "ckb");
        assert_eq!(out.translated_text, "Hello, my friend!");
    }

    #[test]
    fn smart_dual_mode_predicts_and_resolves_correctly() {
        let mut cfg = AppConfig::default();
        cfg.native_lang = "fa".to_string();
        cfg.target_lang = "en".to_string();

        // Mode 2: Persian text -> English
        let (tl, mode) = TranslatorEngine::choose_provisional_target("سلام خوبی؟ میخوام اینو بفرستم", &cfg);
        assert_eq!(tl, "en");
        assert_eq!(mode, SmartMode::FromNative);

        // Mode 1: English text -> Persian
        let (tl2, mode2) = TranslatorEngine::choose_provisional_target("Good morning team", &cfg);
        assert_eq!(tl2, "fa");
        assert_eq!(mode2, SmartMode::ToNative);

        // Mode 1: Kurdish Sorani text when native is Persian -> translates to Persian!
        let (tl3, mode3) = TranslatorEngine::choose_provisional_target("سڵاو چۆنیت هاوڕێ؟", &cfg);
        assert_eq!(tl3, "fa");
        assert_eq!(mode3, SmartMode::ToNative);

        // Now flip native_lang to Kurdish Sorani (`ckb`) and target to Kurmanji (`ku`)
        cfg.native_lang = "ckb".to_string();
        cfg.target_lang = "ku".to_string();
        let (tl4, mode4) = TranslatorEngine::choose_provisional_target("سڵاو چۆنیت هاوڕێ؟", &cfg);
        assert_eq!(tl4, "ku");
        assert_eq!(mode4, SmartMode::FromNative);

        // Authoritative verification guard
        let (resolved, resolved_mode) = TranslatorEngine::resolve_smart_mode("ar", &cfg);
        assert_eq!(resolved, "ckb");
        assert_eq!(resolved_mode, SmartMode::ToNative);
    }
}
