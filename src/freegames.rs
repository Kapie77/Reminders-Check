// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - jogos grátis: fontes (GamerPower e Epic Games Store),
// filtragem, remoção de duplicados e geração de alertas.

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::time::Duration;

use chrono::{DateTime, NaiveDateTime, TimeZone, Utc};
use serde_json::Value;

use crate::model::{FreeGamesSettings, PlatformFilter};

pub const GAMERPOWER_URL: &str = "https://www.gamerpower.com/api/giveaways?platform=pc";
pub const EPIC_URL: &str = "https://store-site-backend-static-ipv4.ak.epicgames.com/freeGamesPromotions?locale=en-US&country=US&allowCountries=US";

pub const MAX_FETCH_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_IMAGE_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_IMAGE_WIDTH: u32 = 640;
pub const MAX_IMAGE_HEIGHT: u32 = 360;
pub const MAX_SEEN: usize = 2000;
pub const MAX_DESCRIPTION_CHARS: usize = 600;
pub const MIN_POLL_MINUTES: u32 = 5;
pub const MAX_POLL_MINUTES: u32 = 24 * 60;
#[allow(dead_code)]
pub const POLL_INTERVAL: Duration = Duration::from_secs(15 * 60);

/// Lojas exibidas no filtro de lojas das configurações.
pub const KNOWN_STORES: [&str; 8] = [
    "Epic Games",
    "Steam",
    "GOG",
    "itch.io",
    "STOVE",
    "IndieGala",
    "DRM-Free",
    "PC",
];

/// Intervalo de verificação efetivo (sempre dentro dos limites aceitos).
pub fn poll_interval(minutes: u32) -> Duration {
    Duration::from_secs(u64::from(minutes.clamp(MIN_POLL_MINUTES, MAX_POLL_MINUTES)) * 60)
}

/// Tipo de oferta gratuita exibida pelo app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FreeGameKind {
    Game,
    EarlyAccess,
}

/// Oferta gratuita normalizada (jogo, acesso antecipado ou chave).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FreeGame {
    pub id: String,
    /// Identificadores alternativos da mesma oferta em outras fontes.
    pub source_ids: Vec<String>,
    pub title: String,
    pub store: &'static str,
    pub kind: FreeGameKind,
    pub key_giveaway: bool,
    pub description: String,
    pub worth: Option<String>,
    pub url: String,
    pub image_url: Option<String>,
    pub published_at: Option<DateTime<Utc>>,
    pub starts_at: Option<DateTime<Utc>>,
    pub end_at: Option<DateTime<Utc>>,
    /// Plataformas informadas pela fonte (ex.: `PC`, `Steam`, `Playstation 4/5`).
    pub platforms: Vec<String>,
}

impl FreeGame {
    /// Todos os identificadores conhecidos desta oferta (principal + aliases).
    pub fn all_ids(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.id.as_str()).chain(self.source_ids.iter().map(String::as_str))
    }

    /// Oferta já disponível para resgate.
    pub fn is_active(&self, now: DateTime<Utc>) -> bool {
        if self.starts_at.is_some_and(|start| start > now) {
            return false;
        }
        self.end_at.is_none_or(|end| end > now)
    }

    /// Oferta que ainda vai começar.
    pub fn is_upcoming(&self, now: DateTime<Utc>) -> bool {
        self.starts_at.is_some_and(|start| start > now)
    }

    /// Indica se a oferta roda em PC (Windows/macOS/Linux).
    pub fn supports_pc(&self) -> bool {
        self.platforms.iter().any(|platform| {
            let lower = platform.to_ascii_lowercase();
            lower == "pc"
                || lower.contains("windows")
                || lower.contains("macos")
                || lower.contains("mac os")
                || lower.contains("linux")
        })
    }

    /// Indica se a oferta está disponível em algum console ou plataforma móvel.
    pub fn supports_console(&self) -> bool {
        self.platforms.iter().any(|platform| {
            let lower = platform.to_ascii_lowercase();
            [
                "playstation",
                "ps4",
                "ps5",
                "xbox",
                "nintendo",
                "switch",
                "android",
                "ios",
                "mobile",
            ]
            .iter()
            .any(|needle| lower.contains(needle))
        })
    }

    pub fn matches_platform(&self, filter: PlatformFilter) -> bool {
        match filter {
            PlatformFilter::All => true,
            PlatformFilter::Pc => self.supports_pc(),
            PlatformFilter::Console => self.supports_console(),
        }
    }

    pub fn store_excluded(&self, excluded_stores: &[String]) -> bool {
        excluded_stores
            .iter()
            .any(|store| store.trim().eq_ignore_ascii_case(self.store))
    }

    /// Aplica os filtros de plataforma e loja das configurações.
    pub fn matches_settings(&self, settings: &FreeGamesSettings) -> bool {
        self.matches_platform(settings.platform) && !self.store_excluded(&settings.excluded_stores)
    }
}

/// Erros de busca/leitura das fontes (nunca incluem URLs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FetchError {
    Network,
    InvalidData,
}

/// Resultado de uma verificação de ofertas.
#[derive(Debug, Clone, Default)]
pub struct AlertBatch {
    /// A primeira verificação apenas registrou as ofertas atuais, sem alertar.
    pub baselined: bool,
    /// Novas ofertas ativas que ainda não tinham sido vistas.
    pub new_alerts: Vec<FreeGame>,
}

/// Baixa e combina as ofertas das duas fontes. Se uma falhar, a outra ainda
/// é usada; só retorna erro quando ambas falham.
pub fn fetch_games() -> Result<Vec<FreeGame>, FetchError> {
    let now = Utc::now();
    let gamerpower = fetch_url(GAMERPOWER_URL).and_then(|text| parse_gamerpower(&text, now));
    let epic = fetch_url(EPIC_URL).and_then(|text| parse_epic(&text, now));
    match (gamerpower, epic) {
        (Ok(gp), Ok(ep)) => {
            let mut games = merge_games(gp, ep);
            sort_games(&mut games, now);
            Ok(games)
        }
        (Ok(gp), Err(_)) => {
            let mut games = merge_games(gp, Vec::new());
            sort_games(&mut games, now);
            Ok(games)
        }
        (Err(_), Ok(ep)) => {
            let mut games = merge_games(Vec::new(), ep);
            sort_games(&mut games, now);
            Ok(games)
        }
        (Err(_), Err(_)) => Err(FetchError::Network),
    }
}

fn fetch_url(url: &str) -> Result<String, FetchError> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(25))
        .user_agent(concat!("Memori/", env!("CARGO_PKG_VERSION")))
        .build();
    let response = agent.get(url).call().map_err(|_| FetchError::Network)?;
    let status = response.status();
    if !(200..300).contains(&status) {
        return Err(FetchError::Network);
    }
    if let Some(len) = response
        .header("Content-Length")
        .and_then(|v| v.trim().parse::<u64>().ok())
    {
        if len as usize > MAX_FETCH_BYTES {
            return Err(FetchError::InvalidData);
        }
    }
    let mut buf = Vec::new();
    response
        .into_reader()
        .take((MAX_FETCH_BYTES + 1) as u64)
        .read_to_end(&mut buf)
        .map_err(|_| FetchError::Network)?;
    if buf.len() > MAX_FETCH_BYTES {
        return Err(FetchError::InvalidData);
    }
    String::from_utf8(buf).map_err(|_| FetchError::InvalidData)
}

/// Baixa uma imagem de capa (somente http/https, com limite de tamanho).
pub fn fetch_image(url: &str) -> Result<Vec<u8>, FetchError> {
    let url = url.trim();
    if !is_safe_http_url(url) {
        return Err(FetchError::InvalidData);
    }
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(20))
        .user_agent(concat!("Memori/", env!("CARGO_PKG_VERSION")))
        .build();
    let response = agent.get(url).call().map_err(|_| FetchError::Network)?;
    let status = response.status();
    if !(200..300).contains(&status) {
        return Err(FetchError::Network);
    }
    if let Some(len) = response
        .header("Content-Length")
        .and_then(|v| v.trim().parse::<u64>().ok())
    {
        if len as usize > MAX_IMAGE_BYTES {
            return Err(FetchError::InvalidData);
        }
    }
    let mut buf = Vec::new();
    response
        .into_reader()
        .take((MAX_IMAGE_BYTES + 1) as u64)
        .read_to_end(&mut buf)
        .map_err(|_| FetchError::Network)?;
    if buf.is_empty() || buf.len() > MAX_IMAGE_BYTES {
        return Err(FetchError::InvalidData);
    }
    Ok(buf)
}

/// Decodifica uma imagem e reduz para caber em `max_width` x `max_height`,
/// preservando a proporção (sem aumentar imagens pequenas).
pub fn decode_thumbnail(bytes: &[u8], max_width: u32, max_height: u32) -> Option<egui::ColorImage> {
    if max_width == 0 || max_height == 0 {
        return None;
    }
    let image = image::load_from_memory(bytes).ok()?;
    let (width, height) = (image.width(), image.height());
    if width == 0 || height == 0 {
        return None;
    }
    let resized = if width > max_width || height > max_height {
        let scale = (max_width as f64 / width as f64).min(max_height as f64 / height as f64);
        let new_width = ((width as f64 * scale).round() as u32).clamp(1, max_width);
        let new_height = ((height as f64 * scale).round() as u32).clamp(1, max_height);
        image.resize_exact(new_width, new_height, image::imageops::FilterType::Triangle)
    } else {
        image
    };
    let rgba = resized.to_rgba8();
    Some(egui::ColorImage::from_rgba_unmultiplied(
        [rgba.width() as usize, rgba.height() as usize],
        rgba.as_raw(),
    ))
}

/// Baixa e prepara uma miniatura de capa pronta para textura do egui.
pub fn fetch_thumbnail(url: &str) -> Result<egui::ColorImage, FetchError> {
    let bytes = fetch_image(url)?;
    decode_thumbnail(&bytes, MAX_IMAGE_WIDTH, MAX_IMAGE_HEIGHT).ok_or(FetchError::InvalidData)
}

/// Interpreta a resposta da API do GamerPower.
pub fn parse_gamerpower(json: &str, now: DateTime<Utc>) -> Result<Vec<FreeGame>, FetchError> {
    let root: Value = serde_json::from_str(json).map_err(|_| FetchError::InvalidData)?;
    let items = root.as_array().ok_or(FetchError::InvalidData)?;
    let mut games = Vec::new();
    for item in items {
        let status = item["status"].as_str().unwrap_or("").trim();
        if !status.eq_ignore_ascii_case("active") {
            continue;
        }
        let kind = match item["type"].as_str().unwrap_or("").trim() {
            "Game" => FreeGameKind::Game,
            "Early Access" => FreeGameKind::EarlyAccess,
            _ => continue,
        };
        let Some(raw_id) = item["id"].as_i64().or_else(|| {
            item["id"]
                .as_str()
                .and_then(|value| value.trim().parse::<i64>().ok())
        }) else {
            continue;
        };
        let title = clean_text(item["title"].as_str().unwrap_or(""));
        if title.is_empty() {
            continue;
        }
        let end_at = parse_gamerpower_date(item["end_date"].as_str().unwrap_or(""));
        if end_at.is_some_and(|end| end <= now) {
            continue;
        }
        let published_at = parse_gamerpower_date(item["published_date"].as_str().unwrap_or(""));
        let platforms = item["platforms"].as_str().unwrap_or("");
        let platform_list = parse_platforms(platforms);
        let url = item["open_giveaway_url"]
            .as_str()
            .map(str::trim)
            .filter(|url| is_safe_http_url(url))
            .or_else(|| {
                item["gamerpower_url"]
                    .as_str()
                    .map(str::trim)
                    .filter(|url| is_safe_http_url(url))
            });
        let Some(url) = url else {
            continue;
        };
        let image_url = ["image", "thumbnail"]
            .iter()
            .find_map(|key| {
                item[*key]
                    .as_str()
                    .map(str::trim)
                    .filter(|url| is_safe_http_url(url))
            })
            .map(str::to_string);
        let description = truncate_chars(
            &clean_multiline(item["description"].as_str().unwrap_or("")),
            MAX_DESCRIPTION_CHARS,
        );
        let worth = match item["worth"].as_str().map(str::trim) {
            Some("") | Some("N/A") | Some("n/a") | None => None,
            Some(value) => Some(value.to_string()),
        };
        games.push(FreeGame {
            id: format!("gamerpower:{raw_id}"),
            source_ids: Vec::new(),
            title: title.clone(),
            store: detect_store(platforms),
            kind,
            key_giveaway: has_key_word(&title),
            description,
            worth,
            url: url.to_string(),
            image_url,
            published_at,
            starts_at: None,
            end_at,
            platforms: platform_list,
        });
    }
    Ok(games)
}

/// Converte o campo `platforms` do GamerPower em uma lista normalizada.
fn parse_platforms(raw: &str) -> Vec<String> {
    let mut platforms: Vec<String> = Vec::new();
    for part in raw.split(',') {
        let token = part.trim();
        if token.is_empty() {
            continue;
        }
        if !platforms
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(token))
        {
            platforms.push(token.to_string());
        }
    }
    if platforms.is_empty() {
        platforms.push("PC".to_string());
    }
    platforms
}

fn parse_gamerpower_date(raw: &str) -> Option<DateTime<Utc>> {
    let raw = raw.trim();
    if raw.is_empty() || raw.eq_ignore_ascii_case("N/A") {
        return None;
    }
    NaiveDateTime::parse_from_str(raw, "%Y-%m-%d %H:%M:%S")
        .ok()
        .map(|naive| Utc.from_utc_datetime(&naive))
}

fn detect_store(platforms: &str) -> &'static str {
    let lower = platforms.to_ascii_lowercase();
    if lower.contains("epic") {
        "Epic Games"
    } else if lower.contains("steam") {
        "Steam"
    } else if lower.contains("gog") {
        "GOG"
    } else if lower.contains("itch") {
        "itch.io"
    } else if lower.contains("stove") {
        "STOVE"
    } else if lower.contains("indiegala") {
        "IndieGala"
    } else if lower.contains("drm-free") || lower.contains("drm free") {
        "DRM-Free"
    } else {
        "PC"
    }
}

/// Palavra "key" ou "keys" isolada (não confunde com "monkey", por exemplo).
pub fn has_key_word(title: &str) -> bool {
    title
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|token| token.eq_ignore_ascii_case("key") || token.eq_ignore_ascii_case("keys"))
}

/// Interpreta a resposta oficial de promoções gratuitas da Epic Games Store.
pub fn parse_epic(json: &str, now: DateTime<Utc>) -> Result<Vec<FreeGame>, FetchError> {
    let root: Value = serde_json::from_str(json).map_err(|_| FetchError::InvalidData)?;
    let elements = root["data"]["Catalog"]["searchStore"]["elements"]
        .as_array()
        .ok_or(FetchError::InvalidData)?;
    let mut games = Vec::new();
    for element in elements {
        if let Some(status) = element["status"].as_str() {
            if !status.eq_ignore_ascii_case("ACTIVE") {
                continue;
            }
        }
        let title = clean_text(element["title"].as_str().unwrap_or(""));
        if title.is_empty() {
            continue;
        }
        let Some((start_at, end_at)) = epic_offer_window(element, now) else {
            continue;
        };
        let raw_id = element["id"]
            .as_str()
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| {
                format!("{}:{}", element["namespace"].as_str().unwrap_or(""), title)
            });
        let slug = epic_slug(element);
        let url = match slug {
            Some(slug) => format!("https://store.epicgames.com/en-US/p/{slug}"),
            None => "https://store.epicgames.com/en-US/free-games".to_string(),
        };
        let mut description = clean_multiline(element["description"].as_str().unwrap_or(""));
        if description.eq_ignore_ascii_case(&title) {
            description.clear();
        }
        let description = truncate_chars(&description, MAX_DESCRIPTION_CHARS);
        let worth = epic_worth(element);
        let image_url = epic_image(element);
        games.push(FreeGame {
            id: format!("epic:{raw_id}"),
            source_ids: Vec::new(),
            title,
            store: "Epic Games",
            kind: FreeGameKind::Game,
            key_giveaway: false,
            description,
            worth,
            url,
            image_url,
            published_at: None,
            starts_at: Some(start_at),
            end_at: Some(end_at),
            platforms: vec!["PC".to_string()],
        });
    }
    Ok(games)
}

fn epic_offer_window(
    element: &Value,
    now: DateTime<Utc>,
) -> Option<(DateTime<Utc>, DateTime<Utc>)> {
    let promotions = &element["promotions"];
    let mut active = None;
    let mut upcoming = None;

    for key in ["promotionalOffers", "upcomingPromotionalOffers"] {
        let Some(groups) = promotions[key].as_array() else {
            continue;
        };
        for group in groups {
            let Some(offers) = group["promotionalOffers"].as_array() else {
                continue;
            };
            for offer in offers {
                let percentage = offer["discountSetting"]["discountPercentage"]
                    .as_i64()
                    .or_else(|| {
                        offer["discountSetting"]["discountPercentage"]
                            .as_f64()
                            .map(|v| v as i64)
                    });
                if percentage != Some(0) {
                    continue;
                }
                let Some(start) = offer["startDate"]
                    .as_str()
                    .and_then(|raw| DateTime::parse_from_rfc3339(raw).ok())
                    .map(|dt| dt.with_timezone(&Utc))
                else {
                    continue;
                };
                let Some(end) = offer["endDate"]
                    .as_str()
                    .and_then(|raw| DateTime::parse_from_rfc3339(raw).ok())
                    .map(|dt| dt.with_timezone(&Utc))
                else {
                    continue;
                };
                if end <= start {
                    continue;
                }
                if start <= now && now < end {
                    if active.is_none() {
                        active = Some((start, end));
                    }
                } else if start > now {
                    if upcoming.is_none() || upcoming.is_some_and(|(old, _)| start < old) {
                        upcoming = Some((start, end));
                    }
                }
            }
        }
    }
    active.or(upcoming)
}

fn epic_image(element: &Value) -> Option<String> {
    let images = element["keyImages"].as_array()?;
    let safe_url = |entry: &Value| {
        entry["url"]
            .as_str()
            .map(str::trim)
            .filter(|url| is_safe_http_url(url))
            .map(str::to_string)
    };
    for preferred in [
        "OfferImageWide",
        "DieselStoreFrontWide",
        "Thumbnail",
        "OfferImageTall",
        "DieselStoreFrontTall",
    ] {
        if let Some(url) = images
            .iter()
            .find(|entry| {
                entry["type"]
                    .as_str()
                    .is_some_and(|kind| kind.eq_ignore_ascii_case(preferred))
            })
            .and_then(safe_url)
        {
            return Some(url);
        }
    }
    images.iter().find_map(safe_url)
}

fn epic_slug(element: &Value) -> Option<String> {
    let valid = |raw: &str| {
        let slug = raw.trim();
        !slug.is_empty()
            && slug != "[]"
            && slug.len() <= 160
            && slug
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    if let Some(slug) = element["productSlug"].as_str().filter(|s| valid(s)) {
        return Some(slug.trim().to_string());
    }
    if let Some(slug) = element["urlSlug"].as_str().filter(|s| valid(s)) {
        return Some(slug.trim().to_string());
    }
    if let Some(mappings) = element["offerMappings"].as_array() {
        for mapping in mappings {
            if let Some(slug) = mapping["pageSlug"].as_str().filter(|s| valid(s)) {
                return Some(slug.trim().to_string());
            }
        }
    }
    None
}

fn epic_worth(element: &Value) -> Option<String> {
    let raw = element["price"]["totalPrice"]["fmtPrice"]["originalPrice"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    let numeric: String = raw
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
        .collect();
    let normalized = numeric.replace(',', ".");
    let value = normalized.parse::<f64>().ok()?;
    if value <= 0.0 {
        return None;
    }
    if raw.starts_with(|c: char| c.is_ascii_digit()) {
        Some(format!("${raw}"))
    } else {
        Some(raw.to_string())
    }
}

/// Junta as duas fontes, removendo duplicados por id e por título normalizado.
/// Quando o mesmo jogo aparece nas duas, a entrada oficial da Epic prevalece.
/// Os ids de todas as fontes ficam guardados como aliases, para que a oferta
/// não volte a alertar quando uma das fontes atrasar a remoção.
pub fn merge_games(gamerpower: Vec<FreeGame>, epic: Vec<FreeGame>) -> Vec<FreeGame> {
    let mut out: Vec<FreeGame> = Vec::new();
    let mut ids: HashSet<String> = HashSet::new();
    let mut title_index: HashMap<String, usize> = HashMap::new();
    for mut game in gamerpower.into_iter().chain(epic.into_iter()) {
        if game.title.trim().is_empty() || !ids.insert(game.id.clone()) {
            continue;
        }
        let key = normalize_title(&game.title);
        if !key.is_empty() {
            if let Some(&idx) = title_index.get(&key) {
                let incoming_epic = game.id.starts_with("epic:");
                let existing_epic = out[idx].id.starts_with("epic:");
                if incoming_epic && !existing_epic {
                    for alias in out[idx].all_ids() {
                        push_source_id(&mut game.source_ids, &game.id, alias);
                    }
                    if game.image_url.is_none() {
                        game.image_url = out[idx].image_url.clone();
                    }
                    out[idx] = game;
                } else {
                    let primary = out[idx].id.clone();
                    for alias in game.all_ids() {
                        push_source_id(&mut out[idx].source_ids, &primary, alias);
                    }
                    if out[idx].image_url.is_none() {
                        out[idx].image_url = game.image_url.clone();
                    }
                }
                continue;
            }
            title_index.insert(key, out.len());
        }
        out.push(game);
    }
    out
}

fn push_source_id(target: &mut Vec<String>, primary: &str, id: &str) {
    if id == primary || target.iter().any(|existing| existing == id) {
        return;
    }
    target.push(id.to_string());
}

/// Normaliza o título para comparar ofertas entre fontes.
pub fn normalize_title(title: &str) -> String {
    let mut text = title.to_lowercase();
    loop {
        let Some(start) = text.find('(') else {
            break;
        };
        let Some(rel_end) = text[start..].find(')') else {
            break;
        };
        text.replace_range(start..=start + rel_end, " ");
    }
    let mut words: Vec<&str> = text.split_whitespace().collect();
    while let Some(last) = words.last() {
        if matches!(*last, "giveaway" | "key" | "keys" | "free") {
            words.pop();
        } else {
            break;
        }
    }
    words
        .join(" ")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect()
}

/// Ordena ofertas ativas primeiro (prazo mais próximo no topo) e depois as
/// que ainda vão começar.
pub fn sort_games(games: &mut [FreeGame], now: DateTime<Utc>) {
    games.sort_by(|a, b| {
        let bucket_a = if a.is_upcoming(now) { 1 } else { 0 };
        let bucket_b = if b.is_upcoming(now) { 1 } else { 0 };
        let time_a = if bucket_a == 0 {
            a.end_at.map(|d| d.timestamp()).unwrap_or(i64::MAX)
        } else {
            a.starts_at.map(|d| d.timestamp()).unwrap_or(i64::MAX)
        };
        let time_b = if bucket_b == 0 {
            b.end_at.map(|d| d.timestamp()).unwrap_or(i64::MAX)
        } else {
            b.starts_at.map(|d| d.timestamp()).unwrap_or(i64::MAX)
        };
        bucket_a
            .cmp(&bucket_b)
            .then(time_a.cmp(&time_b))
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
}

/// Compara as ofertas atuais com o que já foi visto.
/// - Na primeira verificação após ativar, registra tudo em silêncio.
/// - Depois, devolve apenas ofertas ativas ainda não vistas.
/// - Ofertas futuras (upcoming) não geram alerta até ficarem ativas.
pub fn collect_alerts(
    settings: &mut FreeGamesSettings,
    games: &[FreeGame],
    now: DateTime<Utc>,
) -> AlertBatch {
    let active: Vec<&FreeGame> = games.iter().filter(|game| game.is_active(now)).collect();
    if !settings.initialized {
        settings.initialized = true;
        for game in &active {
            remember_game(&mut settings.seen, game);
        }
        return AlertBatch {
            baselined: true,
            new_alerts: Vec::new(),
        };
    }
    let mut new_alerts = Vec::new();
    for game in active {
        let known = game
            .all_ids()
            .any(|id| settings.seen.iter().any(|seen| seen == id));
        // Registra todos os aliases mesmo quando a oferta já era conhecida por
        // outra fonte; assim a troca de id não gera um alerta duplicado depois.
        remember_game(&mut settings.seen, game);
        if !known {
            // Ofertas fora dos filtros são registradas como vistas, mas não alertam.
            if game.matches_settings(settings) {
                new_alerts.push(game.clone());
            }
        }
    }
    AlertBatch {
        baselined: false,
        new_alerts,
    }
}

fn remember_game(seen: &mut Vec<String>, game: &FreeGame) {
    for id in game.all_ids() {
        remember_seen(seen, id);
    }
}

fn remember_seen(seen: &mut Vec<String>, id: &str) {
    if seen.iter().any(|existing| existing == id) {
        return;
    }
    seen.push(id.to_string());
    if seen.len() > MAX_SEEN {
        let extra = seen.len() - MAX_SEEN;
        seen.drain(0..extra);
    }
}

/// Limpa ids inválidos/duplicados e limita o histórico persistido.
pub fn sanitize_settings(settings: &mut FreeGamesSettings) {
    let mut cleaned: Vec<String> = Vec::new();
    for raw in settings.seen.drain(..) {
        let id = raw.trim();
        if id.is_empty() || id.len() > 128 {
            continue;
        }
        if !cleaned.iter().any(|existing| existing == id) {
            cleaned.push(id.to_string());
        }
    }
    if cleaned.len() > MAX_SEEN {
        let extra = cleaned.len() - MAX_SEEN;
        cleaned.drain(0..extra);
    }
    settings.seen = cleaned;
    settings.check_interval_minutes = settings
        .check_interval_minutes
        .clamp(MIN_POLL_MINUTES, MAX_POLL_MINUTES);
    let mut stores: Vec<String> = Vec::new();
    for raw in settings.excluded_stores.drain(..) {
        let store = raw.trim();
        if store.is_empty()
            || store.len() > 64
            || store.chars().any(|c| c.is_control())
            || stores
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(store))
        {
            continue;
        }
        stores.push(store.to_string());
        if stores.len() >= 64 {
            break;
        }
    }
    settings.excluded_stores = stores;
}

/// Aceita apenas URLs http(s) sem espaços/controles e com host.
pub fn is_safe_http_url(url: &str) -> bool {
    let url = url.trim();
    if url.is_empty()
        || url.len() > 2048
        || url.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return false;
    }
    let lower = url.to_ascii_lowercase();
    let rest = if let Some(rest) = lower.strip_prefix("https://") {
        rest
    } else if let Some(rest) = lower.strip_prefix("http://") {
        rest
    } else {
        return false;
    };
    !rest.is_empty() && !rest.starts_with('/')
}

fn clean_text(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn clean_multiline(raw: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for line in raw.lines() {
        let cleaned = clean_text(line);
        if !cleaned.is_empty() {
            lines.push(cleaned);
        }
    }
    lines.join("\n")
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FreeGamesSettings;
    use chrono::TimeZone;

    fn dt(y: i32, m: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(y, m, d, h, mi, 0).unwrap()
    }

    fn game(
        id: &str,
        title: &str,
        starts_at: Option<DateTime<Utc>>,
        end_at: Option<DateTime<Utc>>,
    ) -> FreeGame {
        FreeGame {
            id: id.to_string(),
            source_ids: Vec::new(),
            title: title.to_string(),
            store: "Steam",
            kind: FreeGameKind::Game,
            key_giveaway: false,
            description: String::new(),
            worth: None,
            url: "https://example.com/offer".to_string(),
            image_url: None,
            published_at: None,
            starts_at,
            end_at,
            platforms: vec!["PC".to_string(), "Steam".to_string()],
        }
    }

    #[test]
    fn title_normalization_and_key_word() {
        assert_eq!(
            normalize_title("1000xRESIST (Epic Games) Giveaway"),
            normalize_title("1000xRESIST")
        );
        assert_eq!(
            normalize_title("Nightholme Playtest (Steam) Key Giveaway"),
            "nightholmeplaytest"
        );
        assert!(has_key_word("Nightholme Playtest (Steam) Key Giveaway"));
        assert!(has_key_word("Free KEYS for all"));
        assert!(!has_key_word("Monkey Island Giveaway"));
        assert!(!has_key_word("Keyboard Hero"));
    }

    #[test]
    fn url_validation_rejects_unsafe_values() {
        assert!(is_safe_http_url("https://store.epicgames.com/en-US/p/game"));
        assert!(is_safe_http_url("http://example.com/x"));
        assert!(!is_safe_http_url("javascript:alert(1)"));
        assert!(!is_safe_http_url("ftp://example.com/x"));
        assert!(!is_safe_http_url("https://example.com/has space"));
        assert!(!is_safe_http_url("https:///nohost"));
        assert!(!is_safe_http_url(""));
    }

    #[test]
    fn gamerpower_parses_and_filters() {
        let json = r#"[
            {
                "id": 1,
                "title": "Cool Game (Steam) Giveaway",
                "worth": "$9.99",
                "description": "A cool game.\nSecond line.",
                "open_giveaway_url": "https://www.gamerpower.com/open/cool",
                "published_date": "2026-12-19 10:00:00",
                "type": "Game",
                "platforms": "PC, Steam",
                "end_date": "2026-12-25 23:59:00",
                "status": "Active",
                "image": "https://cdn.example/cool.jpg",
                "thumbnail": "https://cdn.example/cool-thumb.jpg"
            },
            {
                "id": 2,
                "title": "Beta Test Key Giveaway",
                "worth": "N/A",
                "description": "Beta.",
                "open_giveaway_url": "https://www.gamerpower.com/open/beta",
                "published_date": "2026-12-18 10:00:00",
                "type": "Early Access",
                "platforms": "PC, Steam",
                "end_date": "N/A",
                "status": "Active",
                "image": "javascript:alert(1)",
                "thumbnail": "https://cdn.example/beta-thumb.jpg"
            },
            {
                "id": 3,
                "title": "Some DLC",
                "worth": "$4.99",
                "description": "DLC.",
                "open_giveaway_url": "https://www.gamerpower.com/open/dlc",
                "published_date": "2026-12-18 10:00:00",
                "type": "DLC",
                "platforms": "PC, Steam",
                "end_date": "N/A",
                "status": "Active"
            },
            {
                "id": 4,
                "title": "Expired Game",
                "worth": "$5",
                "description": "Old.",
                "open_giveaway_url": "https://www.gamerpower.com/open/old",
                "published_date": "2026-12-01 10:00:00",
                "type": "Game",
                "platforms": "PC, GOG",
                "end_date": "2026-12-10 10:00:00",
                "status": "Active"
            },
            {
                "id": 5,
                "title": "Ended Status",
                "worth": "$5",
                "description": "Ended.",
                "open_giveaway_url": "https://www.gamerpower.com/open/ended",
                "published_date": "2026-12-01 10:00:00",
                "type": "Game",
                "platforms": "PC, GOG",
                "end_date": "N/A",
                "status": "Ended"
            }
        ]"#;
        let now = dt(2026, 12, 19, 12, 0);
        let games = parse_gamerpower(json, now).unwrap();
        assert_eq!(games.len(), 2);
        assert_eq!(games[0].id, "gamerpower:1");
        assert_eq!(games[0].store, "Steam");
        assert_eq!(games[0].kind, FreeGameKind::Game);
        assert!(!games[0].key_giveaway);
        assert_eq!(games[0].worth.as_deref(), Some("$9.99"));
        assert_eq!(games[0].description, "A cool game.\nSecond line.");
        assert_eq!(
            games[0].image_url.as_deref(),
            Some("https://cdn.example/cool.jpg")
        );
        assert!(games[0].is_active(now));
        assert_eq!(games[1].id, "gamerpower:2");
        assert_eq!(games[1].kind, FreeGameKind::EarlyAccess);
        assert!(games[1].key_giveaway);
        assert_eq!(games[1].worth, None);
        assert_eq!(games[1].end_at, None);
        assert_eq!(games[1].store, "Steam");
        assert_eq!(
            games[1].image_url.as_deref(),
            Some("https://cdn.example/beta-thumb.jpg")
        );
    }

    #[test]
    fn epic_parses_active_upcoming_and_skips_discounts() {
        let json = r#"{
            "data": {"Catalog": {"searchStore": {"elements": [
                {
                    "title": "Active Game",
                    "id": "active-id",
                    "namespace": "ns1",
                    "description": "Active Game",
                    "status": "ACTIVE",
                    "productSlug": "active-game-slug",
                    "urlSlug": "ignored-url-slug",
                    "price": {"totalPrice": {"fmtPrice": {"originalPrice": "$19.99"}}},
                    "keyImages": [
                        {"type": "Thumbnail", "url": "https://cdn.example/active-thumb.jpg"},
                        {"type": "OfferImageWide", "url": "https://cdn.example/active-wide.jpg"},
                        {"type": "DieselStoreFrontWide", "url": "https://cdn.example/active-diesel.jpg"}
                    ],
                    "promotions": {
                        "promotionalOffers": [{"promotionalOffers": [
                            {"startDate": "2026-12-19T10:00:00.000Z", "endDate": "2026-12-26T16:00:00.000Z", "discountSetting": {"discountPercentage": 0}}
                        ]}],
                        "upcomingPromotionalOffers": []
                    }
                },
                {
                    "title": "Mystery Game 5",
                    "id": "upcoming-id",
                    "namespace": "ns2",
                    "description": "Mystery Game 5",
                    "status": "ACTIVE",
                    "productSlug": "[]",
                    "urlSlug": "mystery-game-5",
                    "price": {"totalPrice": {"fmtPrice": {"originalPrice": "0"}}},
                    "keyImages": [
                        {"type": "OfferImageWide", "url": "javascript:alert(1)"},
                        {"type": "Thumbnail", "url": "https://cdn.example/mystery-thumb.jpg"}
                    ],
                    "promotions": {
                        "promotionalOffers": [],
                        "upcomingPromotionalOffers": [{"promotionalOffers": [
                            {"startDate": "2026-12-20T16:00:00.000Z", "endDate": "2026-12-21T16:00:00.000Z", "discountSetting": {"discountPercentage": 0}}
                        ]}]
                    }
                },
                {
                    "title": "Discounted Game",
                    "id": "discount-id",
                    "namespace": "ns3",
                    "description": "Discounted Game",
                    "status": "ACTIVE",
                    "productSlug": "discount-game",
                    "urlSlug": "discount-game",
                    "price": {"totalPrice": {"fmtPrice": {"originalPrice": "$9.99"}}},
                    "keyImages": [],
                    "promotions": {
                        "promotionalOffers": [{"promotionalOffers": [
                            {"startDate": "2026-12-19T10:00:00.000Z", "endDate": "2026-12-26T16:00:00.000Z", "discountSetting": {"discountPercentage": 50}}
                        ]}],
                        "upcomingPromotionalOffers": []
                    }
                }
            ]}}}
        }"#;
        let now = dt(2026, 12, 19, 12, 0);
        let games = parse_epic(json, now).unwrap();
        assert_eq!(games.len(), 2);
        assert_eq!(games[0].id, "epic:active-id");
        assert_eq!(games[0].store, "Epic Games");
        assert_eq!(games[0].title, "Active Game");
        assert_eq!(games[0].description, "");
        assert_eq!(games[0].worth.as_deref(), Some("$19.99"));
        assert_eq!(
            games[0].url,
            "https://store.epicgames.com/en-US/p/active-game-slug"
        );
        assert_eq!(
            games[0].image_url.as_deref(),
            Some("https://cdn.example/active-wide.jpg")
        );
        assert!(games[0].is_active(now));
        assert!(!games[0].is_upcoming(now));
        assert_eq!(games[1].id, "epic:upcoming-id");
        assert_eq!(games[1].worth, None);
        assert_eq!(
            games[1].url,
            "https://store.epicgames.com/en-US/p/mystery-game-5"
        );
        assert_eq!(
            games[1].image_url.as_deref(),
            Some("https://cdn.example/mystery-thumb.jpg")
        );
        assert!(!games[1].is_active(now));
        assert!(games[1].is_upcoming(now));
    }

    #[test]
    fn epic_image_falls_back_to_first_safe_url() {
        let element = serde_json::json!({
            "keyImages": [
                {"type": "OfferImageWide", "url": "javascript:alert(1)"},
                {"type": "Custom", "url": "https://cdn.example/fallback.jpg"}
            ]
        });
        assert_eq!(
            epic_image(&element).as_deref(),
            Some("https://cdn.example/fallback.jpg")
        );
        assert_eq!(epic_image(&serde_json::json!({})), None);
    }

    #[test]
    fn merge_prefers_official_epic_entry() {
        let now = dt(2026, 12, 19, 12, 0);
        let gp = vec![FreeGame {
            id: "gamerpower:3899".to_string(),
            title: "1000xRESIST (Epic Games) Giveaway".to_string(),
            store: "Epic Games",
            image_url: Some("https://cdn.example/gamerpower.jpg".to_string()),
            ..game(
                "gamerpower:3899",
                "x",
                None,
                Some(now + chrono::Duration::hours(12)),
            )
        }];
        let ep = vec![FreeGame {
            id: "epic:abc".to_string(),
            title: "1000xRESIST".to_string(),
            store: "Epic Games",
            ..game(
                "epic:abc",
                "x",
                Some(now - chrono::Duration::hours(1)),
                Some(now + chrono::Duration::hours(20)),
            )
        }];
        let merged = merge_games(gp, ep);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].id, "epic:abc");
        assert_eq!(merged[0].title, "1000xRESIST");
        assert_eq!(
            merged[0].image_url.as_deref(),
            Some("https://cdn.example/gamerpower.jpg")
        );
    }

    #[test]
    fn merge_remembers_source_ids_from_both_feeds() {
        let now = dt(2026, 12, 21, 12, 0);
        let gp = vec![FreeGame {
            id: "gamerpower:3901".to_string(),
            title: "Graveyard Keeper (Epic Games) Giveaway".to_string(),
            store: "Epic Games",
            ..game(
                "gamerpower:3901",
                "x",
                None,
                Some(now + chrono::Duration::hours(12)),
            )
        }];
        let ep = vec![FreeGame {
            id: "epic:abc".to_string(),
            title: "Graveyard Keeper".to_string(),
            store: "Epic Games",
            ..game(
                "epic:abc",
                "x",
                Some(now - chrono::Duration::hours(1)),
                Some(now + chrono::Duration::hours(20)),
            )
        }];
        let merged = merge_games(gp, ep);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].id, "epic:abc");
        assert!(merged[0].all_ids().any(|id| id == "epic:abc"));
        assert!(merged[0].all_ids().any(|id| id == "gamerpower:3901"));
    }

    #[test]
    fn alert_is_not_repeated_when_epic_drops_offer_before_gamerpower() {
        let now = dt(2026, 12, 21, 12, 0);
        let gp = FreeGame {
            id: "gamerpower:3901".to_string(),
            title: "Graveyard Keeper (Epic Games) Giveaway".to_string(),
            store: "Epic Games",
            ..game(
                "gamerpower:3901",
                "x",
                None,
                Some(now + chrono::Duration::hours(12)),
            )
        };
        let ep = FreeGame {
            id: "epic:abc".to_string(),
            title: "Graveyard Keeper".to_string(),
            store: "Epic Games",
            ..game(
                "epic:abc",
                "x",
                Some(now - chrono::Duration::hours(1)),
                Some(now + chrono::Duration::hours(20)),
            )
        };
        let merged = merge_games(vec![gp.clone()], vec![ep]);
        let mut settings = FreeGamesSettings::default();
        let batch = collect_alerts(&mut settings, &merged, now);
        assert!(batch.baselined);
        assert!(settings.seen.contains(&"gamerpower:3901".to_string()));
        assert!(settings.seen.contains(&"epic:abc".to_string()));

        // A Epic removeu a oferta, mas o GamerPower ainda lista o mesmo jogo.
        let batch = collect_alerts(&mut settings, &[gp], now);
        assert!(batch.new_alerts.is_empty());
    }

    #[test]
    fn image_fetch_rejects_unsafe_urls_and_thumbnail_decode_resizes() {
        assert_eq!(
            fetch_image("file:///etc/passwd"),
            Err(FetchError::InvalidData)
        );
        assert_eq!(fetch_image(""), Err(FetchError::InvalidData));

        let encode = |width: u32, height: u32| {
            let image = image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
                width,
                height,
                image::Rgba([20, 40, 60, 255]),
            ));
            let mut cursor = std::io::Cursor::new(Vec::new());
            image
                .write_to(&mut cursor, image::ImageFormat::Png)
                .unwrap();
            cursor.into_inner()
        };
        let large = decode_thumbnail(&encode(800, 400), 640, 360).unwrap();
        assert_eq!(large.resolution(), [640, 320]);
        let small = decode_thumbnail(&encode(320, 180), 640, 360).unwrap();
        assert_eq!(small.resolution(), [320, 180]);
        assert!(decode_thumbnail(b"not an image", 640, 360).is_none());
    }

    #[test]
    fn alerts_baseline_then_notify_once_and_ignore_upcoming() {
        let now = dt(2026, 12, 19, 12, 0);
        let mut settings = FreeGamesSettings::default();
        let active = game("a", "Game A", None, Some(now + chrono::Duration::days(1)));
        let upcoming = game(
            "u",
            "Upcoming",
            Some(now + chrono::Duration::days(2)),
            Some(now + chrono::Duration::days(3)),
        );
        let batch = collect_alerts(&mut settings, &[active.clone(), upcoming.clone()], now);
        assert!(batch.baselined);
        assert!(batch.new_alerts.is_empty());
        assert!(settings.initialized);
        assert_eq!(settings.seen, vec!["a".to_string()]);

        let batch = collect_alerts(&mut settings, &[active.clone(), upcoming.clone()], now);
        assert!(!batch.baselined);
        assert!(batch.new_alerts.is_empty());

        let new_game = game("b", "Game B", None, None);
        let batch = collect_alerts(
            &mut settings,
            &[active, upcoming.clone(), new_game.clone()],
            now,
        );
        assert_eq!(batch.new_alerts.len(), 1);
        assert_eq!(batch.new_alerts[0].id, "b");

        let batch = collect_alerts(&mut settings, &[upcoming, new_game], now);
        assert!(batch.new_alerts.is_empty());
        assert!(!settings.seen.contains(&"u".to_string()));
    }

    #[test]
    fn sanitize_settings_dedupes_and_caps() {
        let mut settings = FreeGamesSettings {
            enabled: true,
            initialized: true,
            seen: vec![
                " epic:1 ".to_string(),
                "epic:1".to_string(),
                "".to_string(),
                "gamerpower:2".to_string(),
            ],
            check_interval_minutes: 1,
            platform: PlatformFilter::Pc,
            excluded_stores: vec![" Steam ".to_string(), "steam".to_string(), "".to_string()],
        };
        sanitize_settings(&mut settings);
        assert_eq!(
            settings.seen,
            vec!["epic:1".to_string(), "gamerpower:2".to_string()]
        );
        assert_eq!(settings.check_interval_minutes, MIN_POLL_MINUTES);
        assert_eq!(settings.excluded_stores, vec!["Steam".to_string()]);

        let mut big = FreeGamesSettings::default();
        big.seen = (0..(MAX_SEEN + 25)).map(|i| format!("id:{i}")).collect();
        big.check_interval_minutes = u32::MAX;
        sanitize_settings(&mut big);
        assert_eq!(big.seen.len(), MAX_SEEN);
        assert_eq!(big.seen[0], "id:25");
        assert_eq!(big.check_interval_minutes, MAX_POLL_MINUTES);
    }

    #[test]
    fn platform_and_store_filters_apply_to_alerts() {
        let now = dt(2026, 12, 19, 12, 0);
        let mut pc = game("pc", "PC Game", None, Some(now + chrono::Duration::days(1)));
        pc.platforms = vec!["PC".to_string(), "Steam".to_string()];
        let mut console = game(
            "console",
            "Console Game",
            None,
            Some(now + chrono::Duration::days(1)),
        );
        console.store = "PC";
        console.platforms = vec![
            "PC".to_string(),
            "Playstation 4/5".to_string(),
            "Xbox One/Series X|S".to_string(),
        ];

        let mut settings = FreeGamesSettings::default();
        settings.initialized = true;
        settings.platform = PlatformFilter::Console;
        let batch = collect_alerts(&mut settings, &[pc.clone(), console.clone()], now);
        assert_eq!(batch.new_alerts.len(), 1);
        assert_eq!(batch.new_alerts[0].id, "console");
        assert!(settings.seen.contains(&"pc".to_string()));

        let mut settings = FreeGamesSettings::default();
        settings.initialized = true;
        settings.excluded_stores = vec!["Steam".to_string()];
        let batch = collect_alerts(&mut settings, &[pc, console], now);
        assert_eq!(batch.new_alerts.len(), 1);
        assert_eq!(batch.new_alerts[0].id, "console");

        let mut settings = FreeGamesSettings::default();
        settings.initialized = true;
        settings.platform = PlatformFilter::Pc;
        let batch = collect_alerts(&mut settings, &[game("a", "A", None, None)], now);
        assert_eq!(batch.new_alerts.len(), 1);
    }
}
