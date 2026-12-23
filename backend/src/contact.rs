use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use serde::Serialize;
use thiserror::Error;

use crate::cache::Clock;
use crate::config::ContactConfig;
use crate::models::ContactRequest;

const RESEND_EMAILS_URL: &str = "https://api.resend.com/emails";
const DEFAULT_CONTACT_MAX_REQUESTS: usize = 5;
const DEFAULT_CONTACT_WINDOW_MS: i64 = 60_000;
const RATE_LIMITER_PRUNE_THRESHOLD: usize = 1024;

type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send>>;

/// Internal errors returned by contact email delivery.
#[derive(Debug, Error)]
pub enum ContactDeliveryError {
    #[error("email provider request failed")]
    Transport,
    #[error("email provider rejected message with status {0}")]
    Rejected(u16),
}

/// JSON body sent to the Resend email API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ResendPayload {
    pub from: String,
    pub to: Vec<String>,
    pub subject: String,
    pub reply_to: String,
    pub text: String,
}

/// Builds the Resend REST payload from delivery config and a validated contact message.
pub fn build_resend_payload(config: &ContactConfig, message: &ContactRequest) -> ResendPayload {
    let subject = if message.subject.trim().is_empty() {
        format!("Portfolio contact from {}", message.name)
    } else {
        message.subject.clone()
    };

    ResendPayload {
        from: config.from.clone(),
        to: vec![config.to.clone()],
        subject,
        reply_to: message.email.clone(),
        text: format!(
            "{}\n\n\u{2014} {} <{}>",
            message.message, message.name, message.email
        ),
    }
}

/// Delivery adapter for sending validated contact form messages.
#[derive(Clone)]
pub struct ContactDelivery {
    send: Arc<dyn Fn(ContactRequest) -> BoxFuture<Result<(), ContactDeliveryError>> + Send + Sync>,
}

impl ContactDelivery {
    /// Creates a live delivery adapter backed by the Resend REST API.
    pub fn resend(client: reqwest::Client, config: ContactConfig) -> Self {
        Self {
            send: Arc::new(move |message| {
                let client = client.clone();
                let config = config.clone();
                Box::pin(async move {
                    let payload = build_resend_payload(&config, &message);
                    let response = client
                        .post(RESEND_EMAILS_URL)
                        .header(AUTHORIZATION, format!("Bearer {}", config.api_key))
                        .header(CONTENT_TYPE, "application/json")
                        .json(&payload)
                        .send()
                        .await
                        .map_err(|_| ContactDeliveryError::Transport)?;

                    if response.status().is_success() {
                        Ok(())
                    } else {
                        Err(ContactDeliveryError::Rejected(response.status().as_u16()))
                    }
                })
            }),
        }
    }

    /// Creates a delivery adapter from an async closure for tests.
    pub fn from_fn<F, Fut>(send: F) -> Self
    where
        F: Fn(ContactRequest) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), ContactDeliveryError>> + Send + 'static,
    {
        Self {
            send: Arc::new(move |message| Box::pin(send(message))),
        }
    }

    /// Delivers the validated contact message.
    pub async fn send(&self, message: ContactRequest) -> Result<(), ContactDeliveryError> {
        (self.send)(message).await
    }
}

/// Configuration for per-client contact submission rate limiting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContactRateLimitConfig {
    pub max_requests: usize,
    pub window_ms: i64,
}

impl Default for ContactRateLimitConfig {
    /// Returns the default limit of 5 requests per minute.
    fn default() -> Self {
        Self {
            max_requests: DEFAULT_CONTACT_MAX_REQUESTS,
            window_ms: DEFAULT_CONTACT_WINDOW_MS,
        }
    }
}

/// In-memory per-IP sliding-window rate limiter for `POST /api/contact`.
#[derive(Clone)]
pub struct ContactRateLimiter {
    max_requests: usize,
    window_ms: i64,
    clock: Clock,
    hits: Arc<Mutex<HashMap<String, Vec<i64>>>>,
}

impl ContactRateLimiter {
    /// Creates a new rate limiter with the given window limits and clock.
    pub fn new(config: ContactRateLimitConfig, clock: Clock) -> Self {
        Self {
            max_requests: config.max_requests,
            window_ms: config.window_ms,
            clock,
            hits: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Records a request for the client key and returns `true` when within the limit.
    pub fn allow(&self, client_key: &str) -> bool {
        let now = self.clock.now_ms();
        let cutoff = now - self.window_ms;

        let mut hits = self
            .hits
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        if hits.len() > RATE_LIMITER_PRUNE_THRESHOLD {
            hits.retain(|_, timestamps| {
                timestamps.retain(|ts| *ts > cutoff);
                !timestamps.is_empty()
            });
        }

        let timestamps = hits.entry(client_key.to_owned()).or_default();
        timestamps.retain(|ts| *ts > cutoff);

        if timestamps.len() >= self.max_requests {
            return false;
        }

        timestamps.push(now);
        true
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicI64, Ordering};

    use crate::cache::Clock;
    use crate::config::ContactConfig;
    use crate::models::ContactRequest;

    use super::{ContactRateLimitConfig, ContactRateLimiter, ResendPayload, build_resend_payload};

    #[test]
    fn builds_resend_payload_with_default_and_custom_subjects() {
        let config = ContactConfig {
            api_key: "key".to_owned(),
            to: "owner@example.com".to_owned(),
            from: "portfolio@example.com".to_owned(),
        };

        let blank_subject_msg = ContactRequest {
            name: "Jane Doe".to_owned(),
            email: "jane@example.com".to_owned(),
            subject: "   ".to_owned(),
            message: "Hello there".to_owned(),
            website: None,
        };
        let payload = build_resend_payload(&config, &blank_subject_msg);
        assert_eq!(
            payload,
            ResendPayload {
                from: "portfolio@example.com".to_owned(),
                to: vec!["owner@example.com".to_owned()],
                subject: "Portfolio contact from Jane Doe".to_owned(),
                reply_to: "jane@example.com".to_owned(),
                text: "Hello there\n\n\u{2014} Jane Doe <jane@example.com>".to_owned(),
            }
        );

        let custom_subject_msg = ContactRequest {
            subject: "Custom Subject".to_owned(),
            ..blank_subject_msg
        };
        let payload = build_resend_payload(&config, &custom_subject_msg);
        assert_eq!(payload.subject, "Custom Subject");
    }

    #[test]
    fn enforces_rate_limit_window_per_client() {
        let now = Arc::new(AtomicI64::new(10_000));
        let now_clone = Arc::clone(&now);
        let limiter = ContactRateLimiter::new(
            ContactRateLimitConfig {
                max_requests: 2,
                window_ms: 60_000,
            },
            Clock::from_fn(move || now_clone.load(Ordering::SeqCst)),
        );

        assert!(limiter.allow("1.2.3.4"));
        assert!(limiter.allow("1.2.3.4"));
        assert!(!limiter.allow("1.2.3.4"));
        assert!(limiter.allow("5.6.7.8"));

        now.fetch_add(60_001, Ordering::SeqCst);
        assert!(limiter.allow("1.2.3.4"));
    }
}
