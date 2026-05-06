/*
models/news.rs

RSSを設定するときに使う構造体の定義
リンクを保持しとく用の構造体を定義
*/

#[derive(Debug, Clone)]
// 取得するRSSを設定するときの構造体
pub struct NewsRss {
    // ニュースにidを振るときの最初の番号
    pub id_start: u16,
    // ニュースのジャンル
    pub genre: String,
    // RSSのURL
    pub rss_url: String,
}
impl NewsRss {
    pub fn new(id_start: u16, genre: &str, rss_url: &str) -> Self {
        Self {
            id_start,
            genre: genre.to_string(),
            rss_url: rss_url.to_string(),
        }
    }
}

// idとリンクとタイトルを関連付けて保持しておく用
#[derive(Debug, Clone)]
pub struct FeedItem {
    pub id: u16,
    pub genre: String,
    pub link: String,
}
impl FeedItem {
    pub fn new(id: u16, genre: &str, link: &str) -> Self {
        Self {
            id,
            genre: genre.to_string(),
            link: link.to_string(),
        }
    }
}
