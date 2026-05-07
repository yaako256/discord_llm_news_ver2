// config.rs

// RSS設定用構造体
use crate::models::news::NewsRss;

// 環境変数取得用
use dotenvy::dotenv;
use std::env;

// LLMのモデル

pub const LLM_MODEL_USE: &[&str] = &[
    "gemini-3-flash-preview", // 1. 無料の中では最新？
    "gemini-3-flash-lite-preview",       // 2. 速度と精度のバランス（要約向き）
    "gemini-2.5-flash",  // 3. 高速・低負荷（単純な選別向き）
    "gemini-2.5-flash-lite",       // 5. 旧世代だが軽量な予備用
    "gemini-2.5-pro"
]; 
/*
pub const LLM_MODEL_USE: &[&str] = &[
    "gemini-1.5-flash",       // 1. 速度と精度のバランス（要約向き）
    "gemini-2.5-flash-lite",  // 2. 高速・低負荷（単純な選別向き）
    "gemini-2.5-pro",       // 3. 最高性能。複雑な推論や長文読解が可能。
];
 */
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
// HTTPのタイムアウト
//pub const NEWS_RSS_TIMEOUT: u64 = 10;
//pub const NEWS_BODY_TIMEOUT: u64 = 30;
//pub const LLM_THINK_TIMEOUT: u64 = 180;
pub const HTTP_TIMEOUT :u64 = 180;

// タイトルのHTMLタグ
pub const NEWS_TITLE_TAG: &str = "h1.articleTtl";
// 本文のHTMLタグ
pub const NEWS_BODY_TAG: &str = "div.articleBody";


/*
yahooのRSS[https://news.yahoo.co.jp/rss]の
カテゴリごとのニュースから取得。
トピックスは本文へのurlじゃなかった。
*/
/*
pub fn get_news_config() -> Vec<NewsRss> {
    vec![
        NewsRss::new(
            100,
            "国内",
            "https://news.yahoo.co.jp/rss/categories/domestic.xml",
        ),
        NewsRss::new(
            200,
            "国際",
            "https://news.yahoo.co.jp/rss/categories/world.xml",
        ),
        NewsRss::new(
            300,
            "経済",
            "https://news.yahoo.co.jp/rss/categories/business.xml",
        ),
        NewsRss::new(
            400,
            "エンタメ",
            "https://news.yahoo.co.jp/rss/categories/entertainment.xml",
        ),
        NewsRss::new(
            500,
            "スポーツ",
            "https://news.yahoo.co.jp/rss/categories/sports.xml",
        ),
        NewsRss::new(600, "IT", "https://news.yahoo.co.jp/rss/categories/it.xml"),
        NewsRss::new(
            700,
            "科学",
            "https://news.yahoo.co.jp/rss/categories/science.xml",
        ),
        NewsRss::new(
            800,
            "ライフ",
            "https://news.yahoo.co.jp/rss/categories/life.xml",
        ),
        NewsRss::new(
            900,
            "地域",
            "https://news.yahoo.co.jp/rss/categories/local.xml",
        ),
    ]
}
     */
    pub fn get_news_config() -> Vec<NewsRss> {
    vec![
        NewsRss::new(
            100,
            "主要",
            "https://news.livedoor.com/topics/rss/top.xml",
        ),
        NewsRss::new(
            200,
            "国内",
            "https://news.livedoor.com/topics/rss/dom.xml",
        ),
        NewsRss::new(
            300,
            "海外",
            "https://news.livedoor.com/topics/rss/int.xml",
        ),
        NewsRss::new(
            400,
            "IT・経済",
            "https://news.livedoor.com/topics/rss/eco.xml",
        ),
        NewsRss::new(
            500,
            "芸能",
            "https://news.livedoor.com/topics/rss/ent.xml",
        ),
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
    pub discord_webhook_error_urls:Vec<String>,
    pub gemini_api_key: String,
}
impl Config {
    pub fn from_env() -> Self {
        // envファイルから環境変数をロードする
        dotenv().ok();

        // 取得
        let urls = env::var("DISCORD_WEBHOOK_URL").unwrap_or_default();
        let e_urls = env::var("DISCORD_WEBHOOK_ERROR_URL").unwrap_or_default();
        let gemini_api_key =  env::var("GEMINI_API_KEY").unwrap_or_default();

        // カンマで区切って Vec<String> に変換
        let discord_webhook_urls: Vec<String> = urls.split(',').map(|s| s.to_string()).collect();
        let discord_webhook_error_urls: Vec<String> = e_urls.split(',').map(|s| s.to_string()).collect();
        Self {
            discord_webhook_urls,
            discord_webhook_error_urls,
            gemini_api_key
        }
    }
}


// クライアントを静的に保持して再利用する（パフォーマンス向上）
use std::time::Duration;
use once_cell::sync::Lazy;
use reqwest::blocking::Client;
pub static HTTP_CLIENT: Lazy<Client> = Lazy::new(|| {
    Client::builder()
        .timeout(Duration::from_secs(HTTP_TIMEOUT))
        .build()
        .expect("Failed to create HTTP client")
});
