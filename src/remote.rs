// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Reminders Check - envio de notificações remotas (Telegram e Discord).

use std::time::Duration;

use serde_json::{json, Value};

use crate::i18n::Tr;
use crate::model::{DiscordSettings, TelegramSettings};

const TELEGRAM_API: &str = "https://api.telegram.org";

/// Canais de notificação remota suportados.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Telegram,
    Discord,
}

impl Channel {
    pub const ALL: [Channel; 2] = [Channel::Telegram, Channel::Discord];

    pub fn index(self) -> usize {
        match self {
            Channel::Telegram => 0,
            Channel::Discord => 1,
        }
    }

    pub fn label(self, tr: &Tr) -> &'static str {
        match self {
            Channel::Telegram => tr.telegram_title,
            Channel::Discord => tr.discord_title,
        }
    }
}

/// Envia uma mensagem pelo Bot API do Telegram.
pub fn send_telegram(settings: &TelegramSettings, text: &str) -> Result<(), String> {
    let token = settings.bot_token.trim();
    let chat_id = settings.chat_id.trim();
    if token.is_empty() || chat_id.is_empty() {
        return Err("missing bot token or chat ID".to_string());
    }
    if token
        .chars()
        .any(|c| c.is_whitespace() || matches!(c, '/' | '?' | '#' | '%'))
    {
        return Err("invalid bot token".to_string());
    }
    telegram_request(TELEGRAM_API, token, chat_id, text)
}

fn telegram_request(base_url: &str, token: &str, chat_id: &str, text: &str) -> Result<(), String> {
    let url = format!("{}/bot{token}/sendMessage", base_url.trim_end_matches('/'));
    let payload = json!({
        "chat_id": chat_id,
        "text": text,
        "disable_web_page_preview": true,
    });
    post_json(&url, &payload.to_string()).map(|_| ())
}

/// Envia uma mensagem para um canal do Discord através de um webhook.
pub fn send_discord(settings: &DiscordSettings, text: &str) -> Result<(), String> {
    let url = settings.webhook_url.trim();
    if url.is_empty() {
        return Err("missing webhook URL".to_string());
    }
    if !is_valid_discord_webhook(url) {
        return Err("invalid Discord webhook URL".to_string());
    }
    discord_request(url, text)
}

/// Aceita apenas URLs de webhook do Discord (https).
pub fn is_valid_discord_webhook(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    let Some(rest) = lower.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let allowed_host = matches!(
        host,
        "discord.com"
            | "www.discord.com"
            | "discordapp.com"
            | "www.discordapp.com"
            | "ptb.discord.com"
            | "canary.discord.com"
    );
    allowed_host && rest.contains("/api/webhooks/")
}

fn discord_request(url: &str, text: &str) -> Result<(), String> {
    // O Discord limita o conteúdo de uma mensagem a 2000 caracteres.
    let content: String = text.chars().take(1900).collect();
    let payload = json!({
        "content": content,
        "allowed_mentions": { "parse": [] },
    });
    post_json(url, &payload.to_string()).map(|_| ())
}

fn post_json(url: &str, body: &str) -> Result<String, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(20))
        .build();
    match agent
        .post(url)
        .set("Content-Type", "application/json")
        .send_string(body)
    {
        Ok(response) => Ok(response.into_string().unwrap_or_default()),
        Err(ureq::Error::Status(code, response)) => {
            let body = response.into_string().unwrap_or_default();
            Err(describe_http_error(code, &body))
        }
        // Não inclui a URL na mensagem para não vazar tokens nos avisos da interface.
        Err(ureq::Error::Transport(transport)) => {
            Err(format!("network error: {}", transport.kind()))
        }
    }
}

fn describe_http_error(code: u16, body: &str) -> String {
    if let Ok(value) = serde_json::from_str::<Value>(body) {
        if let Some(description) = value.get("description").and_then(|v| v.as_str()) {
            return format!("HTTP {code}: {description}");
        }
        if let Some(message) = value.get("message").and_then(|v| v.as_str()) {
            return format!("HTTP {code}: {message}");
        }
    }
    let trimmed = body.trim();
    if trimmed.is_empty() {
        format!("HTTP {code}")
    } else {
        let snippet: String = trimmed.chars().take(160).collect();
        format!("HTTP {code}: {snippet}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;
    use std::thread;

    /// Servidor HTTP local que captura uma requisição e responde com o status
    /// e o corpo indicados.
    fn spawn_mock(status: u16, body: &'static str) -> (String, mpsc::Receiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut data = Vec::new();
            let mut buf = [0u8; 4096];
            loop {
                let n = stream.read(&mut buf).unwrap_or(0);
                if n == 0 {
                    break;
                }
                data.extend_from_slice(&buf[..n]);
                let text = String::from_utf8_lossy(&data);
                if let Some(pos) = text.find("\r\n\r\n") {
                    let headers = text[..pos].to_ascii_lowercase();
                    let len = headers
                        .lines()
                        .find_map(|line| line.strip_prefix("content-length:"))
                        .and_then(|v| v.trim().parse::<usize>().ok())
                        .unwrap_or(0);
                    if data.len() >= pos + 4 + len {
                        break;
                    }
                }
            }
            let _ = tx.send(String::from_utf8_lossy(&data).to_string());
            let reason = if (200..300).contains(&status) {
                "OK"
            } else {
                "Error"
            };
            let response = format!(
                "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(response.as_bytes());
            let _ = stream.flush();
        });
        (format!("http://{addr}"), rx)
    }

    #[test]
    fn telegram_request_sends_expected_payload() {
        let (base, rx) = spawn_mock(200, r#"{"ok":true}"#);
        telegram_request(&base, "123:abc", "42", "hello").unwrap();
        let req = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(req.starts_with("POST /bot123:abc/sendMessage HTTP/1.1"));
        assert!(req.contains("\"chat_id\":\"42\""));
        assert!(req.contains("\"text\":\"hello\""));
        assert!(req.contains("\"disable_web_page_preview\":true"));
    }

    #[test]
    fn discord_request_sends_expected_payload() {
        let (base, rx) = spawn_mock(204, "");
        discord_request(&format!("{base}/api/webhooks/1/token"), "hello").unwrap();
        let req = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(req.starts_with("POST /api/webhooks/1/token HTTP/1.1"));
        assert!(req.contains("\"content\":\"hello\""));
        assert!(req.contains("\"allowed_mentions\":{\"parse\":[]}"));
    }

    #[test]
    fn http_errors_are_described_without_secrets() {
        let (base, _rx) = spawn_mock(401, r#"{"ok":false,"description":"Unauthorized"}"#);
        let err = telegram_request(&base, "123:secret", "42", "hello").unwrap_err();
        assert_eq!(err, "HTTP 401: Unauthorized");
        assert!(!err.contains("secret"));

        let (base, _rx) = spawn_mock(404, r#"{"message":"Unknown Webhook","code":10015}"#);
        let err = discord_request(&format!("{base}/api/webhooks/1/token"), "hello").unwrap_err();
        assert_eq!(err, "HTTP 404: Unknown Webhook");
    }

    #[test]
    fn validates_discord_webhook_urls() {
        assert!(is_valid_discord_webhook(
            "https://discord.com/api/webhooks/123/abc"
        ));
        assert!(is_valid_discord_webhook(
            "https://discordapp.com/api/webhooks/123/abc"
        ));
        assert!(is_valid_discord_webhook(
            "https://ptb.discord.com/api/webhooks/123/abc"
        ));
        assert!(!is_valid_discord_webhook(
            "http://discord.com/api/webhooks/123/abc"
        ));
        assert!(!is_valid_discord_webhook(
            "https://evil.example/api/webhooks/123/abc"
        ));
        assert!(!is_valid_discord_webhook("https://discord.com/other"));
        assert!(!is_valid_discord_webhook(""));
    }

    #[test]
    fn rejects_invalid_telegram_token() {
        let settings = TelegramSettings {
            enabled: true,
            bot_token: "bad token/with/slash".to_string(),
            chat_id: "42".to_string(),
        };
        assert_eq!(
            send_telegram(&settings, "hi").unwrap_err(),
            "invalid bot token"
        );
    }
}
