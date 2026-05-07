pub mod config;
pub mod controller;
pub mod models;

// LLMにリクエストするときの型
use crate::models::dtos::{Phase1RequestFmt, Phase2RequestFmt, Phase3RequestFmt};

// RSS初期設定を受け取るための型
use crate::models::news::{FeedItem, NewsRss};

// RSSの情報をURLから持ってくる関数
use crate::controller::{fetch_rss, filter_item};

// LLMに聞く関数
use crate::controller::llm_request;
use std::fs;
use anyhow::{Context, Result};
/// ニュースをRSSから取得、LLMで要約、discordに送信できる形にしてreturn
pub fn generate_news_summary(
    news_vec: &[NewsRss],
    config: &config::Config,
    errors: &mut Vec<String>,
) -> String {
    // RSSからニュース一覧を取得
    let (feed_items, request_vec): (Vec<FeedItem>, Vec<Phase1RequestFmt>) =
        fetch_rss::news_rss_fetch(&news_vec, errors);

    // feed_itemsが取得できなかった時のエラー
    if feed_items.is_empty() {
        errors.push("feed_itemsが取得できなかった".to_string());
        return String::new();
    }

    // 1,2回目用のプロンプトを入手
    let prompt = match fs::read_to_string("prompts/selection.md"){
        Ok(pro) => pro,
        Err(_) => {
            errors.push(format!("missing prompt import [Phase 1,2]"));
            return "".to_string();
        }
    };

    // 1回目のリクエスト
    let id_list: Vec<u16> = match llm_request::phase_1_2_request(
        "Phase1",
        prompt.as_str(),
        "3つずつ",
        &request_vec,
        &config,
        errors,
    ) {
        Ok(res) => res,
        Err(e) => {
            errors.push(format!("Error:{:?}", e));
            return "".to_string();
        }
    };

    // 2回目のリクエストの型にする。
    let request_vec: Vec<Phase2RequestFmt> =
        match filter_item::filter_feed_items(feed_items, &id_list, errors) {
            Ok(res) => res,
            Err(e) => {
                errors.push(format!("Error:{:?}", e));
                return "".to_string();
            }
        };

    // 2回目のリクエスト
    let id_list: Vec<u16> = match llm_request::phase_1_2_request(
        "Phase2",
        prompt.as_str(),
        "1つずつ",
        &request_vec,
        &config,
        errors,
    ) {
        Ok(res) => res,
        Err(e) => {
            errors.push(format!("Error:{:?}", e));
            return "".to_string();
        }
    };

    // 3回目のリクエストの型にする。
    let request_vec : Vec<Phase3RequestFmt>=  filter_item::filter_second_items(request_vec,&id_list);

    // 3回目用のプロンプトを入手
    let prompt = match fs::read_to_string("prompts/summary.md"){
        Ok(pro) => pro,
        Err(_) => {
            errors.push(format!("missing prompt import [Phase 3]"));
            return "".to_string();
        }
    };


    // 3回目のリクエストをする
    let text_md: String = match llm_request::phase_3_request(
        prompt.as_str(),
        &request_vec,
        &config,
        errors,
    ) {
        Ok(res) => res,
        Err(e) => {
            errors.push(format!("Error:{:?}", e));
            return "".to_string();
        }
    };

    // テキストをreturn
    text_md
}
