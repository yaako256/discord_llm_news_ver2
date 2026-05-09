//lib.rs
pub mod config;
pub mod controller;
pub mod discord;
pub mod models;

// LLMにリクエストするときの型
use crate::models::dtos::{Phase1RequestFmt, Phase2RequestFmt, Phase3RequestFmt};

// RSS初期設定を受け取るための型
use crate::models::news::{FeedItem, NewsRss};

// RSSの情報をURLから持ってくる関数
use crate::controller::{fetch_rss, filter_item};

// 小休止用
use std::{thread, time::Duration};

// LLMに聞く関数
use crate::controller::llm_request;

// プロンプト読み込み
use std::fs;

// エラーレスポンス
use anyhow::{Context, Result};

/// ニュースをRSSから取得、LLMで要約してDiscord用テキストを作成
/// 致命的なエラーは Result の Err として返し、
/// 非致命的なログや経過は errors: &mut Vec<String> に蓄積する
pub fn generate_news_summary(
    news_vec: &[NewsRss],
    config: &config::Config,
    errors: &mut Vec<String>,
) -> Result<String> {
    // RSSからニュース一覧を取得
    let (feed_items, request_vec): (Vec<FeedItem>, Vec<Phase1RequestFmt>) =
        fetch_rss::news_rss_fetch(news_vec, errors);

    if feed_items.is_empty() {
        // anyhow::bail! で即座にエラーリターン
        anyhow::bail!("RSSからのアイテム取得がゼロ件");
    }

    // 1,2回目用のプロンプトを入手
    let prompt =
        fs::read_to_string("prompts/selection.md").context("missing prompt import [Phase 1,2]")?;

    // 小休止
    thread::sleep(Duration::from_millis(config::SLEEP_LLM_TIME));

    // --- Phase 1: 候補の絞り込み ---
    let id_list =
        llm_request::phase_1_2_request("Phase1", &prompt, "3つずつ", &request_vec, config, errors)
            .context("Phase1 (候補絞り込み) で致命的なエラーが発生しました")?;

    // --- フィルタリング 1 ---
    let request_2_vec: Vec<Phase2RequestFmt> =
        filter_item::filter_feed_items(feed_items, &id_list, errors)
            .context("Phase2用データのフィルタリングに失敗しました")?;

    // 小休止
    thread::sleep(Duration::from_millis(config::SLEEP_LLM_TIME));

    // --- Phase 2: さらに厳選 ---
    let id_list = llm_request::phase_1_2_request(
        "Phase2",
        &prompt,
        "1つずつ",
        &request_2_vec,
        config,
        errors,
    )
    .context("Phase2 (厳選) で致命的なエラーが発生しました")?;

    // --- フィルタリング 2 ---
    let request_3_vec: Vec<Phase3RequestFmt> =
        filter_item::filter_second_items(request_2_vec, &id_list);
    if request_3_vec.is_empty() {
        anyhow::bail!("Phase2後の有効なアイテムがゼロ件になりました。");
    }

    // 小休止
    thread::sleep(Duration::from_millis(config::SLEEP_LLM_TIME));

    // --- Phase 3: 要約の生成 ---
    // 3回目用のプロンプトを入手
    let prompt =
        fs::read_to_string("prompts/summary.md").context("missing prompt import [Phase 3]")?;

    // 3回目のリクエストをする
    let final_text = llm_request::phase_3_request(&prompt, &request_3_vec, config, errors)
        .context("Phase3 (要約生成) で致命的なエラーが発生しました")?;

    Ok(final_text)
}
