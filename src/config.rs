/*
config.rs

定数などを設定するところ
 */
// RSS設定用構造体
use crate::models::news::NewsRss;

// 環境変数取得用
use dotenvy::dotenv;
use std::env;

// LLMのモデル
pub const LLM_MODEL_USE: &[&str] = &[
    "gemini-3.1-flash-lite-preview",
    "gemini-3-flash-preview",
    "gemini-2.5-flash",
    "gemini-2.5-flash-lite",
    "gemini-2.5-pro",
];

// RSSから最新のニュースをいくつ扱うか
pub const RSS_GET_NUM: usize = 10;

// 1回のLLMリクエストで何回リトライするか
pub const MAX_RETRIES: u8 = 5;

// サーバ負荷対策で何ミリ秒待つか
pub const SLEEP_RSS: u64 = 1000;
pub const SLEEP_NEWS_BODY: u64 = 5000;

// Geminiに聞く時(ミス時)の待機時間
// 待ち時間はどうでもいいので適当に長めにとってる
pub const SLEEP_LLM_TIME: u64 = 31000;

// 指数バックオフで何倍ずつ増やすか
pub const BACKOFF_FACTOR: f64 = 1.3;
// 指数バックオフしたときの最大待機時間
pub const SLEEP_LLM_TIME_MAX: u64 = 120000;

// タイムアウト時間の設定
// HTTPのタイムアウト秒数設定
pub const HTTP_TIMEOUT: u64 = 180;

// タイトルのHTMLタグ
pub const NEWS_TITLE_TAG: &str = "h1.articleTtl";
// 本文のHTMLタグ
pub const NEWS_BODY_TAG: &str = "div.articleBody";

pub fn get_news_config() -> Vec<NewsRss> {
    vec![
        NewsRss::new(100, "主要", "https://news.livedoor.com/topics/rss/top.xml"),
        NewsRss::new(200, "国内", "https://news.livedoor.com/topics/rss/dom.xml"),
        NewsRss::new(300, "海外", "https://news.livedoor.com/topics/rss/int.xml"),
        NewsRss::new(
            400,
            "IT・経済",
            "https://news.livedoor.com/topics/rss/eco.xml",
        ),
        NewsRss::new(500, "芸能", "https://news.livedoor.com/topics/rss/ent.xml"),
        NewsRss::new(
            600,
            "スポーツ",
            "https://news.livedoor.com/topics/rss/spo.xml",
        ),
    ]
}

// 環境変数の取得
pub struct Config {
    pub discord_webhook_urls: Vec<String>,
    pub discord_webhook_error_urls: Vec<String>,
    pub gemini_api_key: String,
}
impl Config {
    pub fn from_env() -> Self {
        // envファイルから環境変数をロードする
        dotenv().ok();

         // WebhookURLを入れる型の作成
        let mut discord_webhook_urls = Vec::new();
        let mut discord_webhook_error_urls = Vec::new();

        // 環境変数をループで回し、振り分ける。
        for (key, value) in env::vars() {
            if key.starts_with("DISCORD_WEBHOOK_URL_") {
                discord_webhook_urls.push(value);
            } else if key.starts_with("DISCORD_WEBHOOK_ERROR_URL_") {
                discord_webhook_error_urls.push(value);
            }
        }

       // 読み込み順序が不定なので、一応ソートする。
        discord_webhook_urls.sort();
        discord_webhook_error_urls.sort();


        // apiキーの取得
        let gemini_api_key = env::var("GEMINI_API_KEY").unwrap_or_default();
        
        Self {
            discord_webhook_urls,
            discord_webhook_error_urls,
            gemini_api_key,
        }
    }
}

// クライアントを静的に保持して再利用する（パフォーマンス向上）
use once_cell::sync::Lazy;
use reqwest::blocking::Client;
use std::time::Duration;
pub static HTTP_CLIENT: Lazy<Client> = Lazy::new(|| {
    Client::builder()
        .timeout(Duration::from_secs(HTTP_TIMEOUT))
        .build()
        .expect("Failed to create HTTP client")
});
