// main.rs

use discord_llm_news_ver2::config;
use discord_llm_news_ver2::discord::send;
use discord_llm_news_ver2::generate_news_summary;
use discord_llm_news_ver2::models::news::NewsRss;

fn main() {
    // 環境変数等取得
    let config = config::Config::from_env();

    // 扱うニュース一覧を取得
    let news_vec: Vec<NewsRss> = config::get_news_config();

    // エラーログを保持する変数
    let mut errors: Vec<String> = Vec::new();

    // RSSフィードとLLMを使って文章作成
    let res_text = match generate_news_summary(&news_vec, &config, &mut errors) {
        Ok(text) => text,
        Err(e) => {
            errors.push(format!("{}", e));
            "".to_string()
        }
    };

    // 対象テキストをdiscordに送信
    if res_text != "" {
        match send::send_message(&res_text, &config.discord_webhook_urls, &mut errors) {
            Ok(_) => (),
            Err(e) => {
                errors.push(format!("{}", e));
            }
        };
    };

    // エラーログもdiscordに送信
    if !errors.is_empty() {
        let error_text = format!("## エラーログ\n```\n{}\n```", errors.join("\n"));
        // エラー送信自体が失敗する可能性を考慮し、ここではこれ以上 errors に push しない
        let mut send_errors = Vec::new();
        match send::send_message(
            &error_text,
            &config.discord_webhook_error_urls,
            &mut send_errors,
        ) {
            Ok(_) => (),
            Err(e) => {
                errors.push(format!("{}", e));
            }
        };

        if !send_errors.is_empty() {
            // Discord 送信すら失敗した場合は、最終手段として標準エラー出力に出して終了する
            // (eprintln! ではなくログライブラリ推奨だが、パニック回避のため)
            std::process::exit(1);
        }
    }
}
