/*
discord/send.rs

discordに送信する
*/
// dtoが定義されたところ
use crate::discord::dtos;
// HTTPクライアント
use crate::config::HTTP_CLIENT;
// エラーハンドリング用
use anyhow::{Context, Result};

/// discordにメッセージを送信する
pub fn send_message(content: &str, webhook_urls: &[String], errors: &mut Vec<String>) -> Result<()> {
    // 構造体に
    let message = dtos::Message::new(content);

    for url in webhook_urls {
        // 各送信処理を個別に実行し、エラーをハンドリングする
        if let Err(e) = send_single_webhook(url, &message) {
            // エラーログをerrorsに追加
            errors.push(format!("{:?}", e));
        }
    }

    // 関数自体のResultは、送信処理全体が「実行されたか」を返す
    Ok(())
}

/// 単一のWebhookへ送信する内部関数（可読性のために切り出し）
fn send_single_webhook(url: &str, message: &dtos::Message) -> Result<()> {
    let response = HTTP_CLIENT
        .post(url)
        .json(message)
        .send()
        .with_context(|| "Discordサーバーとの通信に失敗しました")?;

    if !response.status().is_success() {
        let status = response.status();
        // response.text()は所有権を消費するため、失敗時のみ実行
        let body = response.text().unwrap_or_else(|_| "レスポンスボディを読み取れません".into());
        anyhow::bail!("Discord投稿失敗 [{}]: {}", status, body);
    }

    Ok(())
}