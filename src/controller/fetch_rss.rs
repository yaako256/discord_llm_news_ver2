/*
controller/fetch_rss.rs

URLからRSSのxmlを取得。
それを解析し構造体にする。
*/
// RSS取得用
use rss::Channel;

// HTTP用
use reqwest;

// HTMLを純粋なテキストに直す用
use ammonia;

// サーバ負荷対策で待つために使う
use std::{thread, time::Duration};

// エラーハンドリング用
use anyhow::{Context, Result};

use crate::models::dtos::Phase1RequestFmt;
use crate::models::news::{FeedItem, NewsRss};
use crate::config::{RSS_GET_NUM, SLEEP_RSS};

// RSSの情報を引っ張ってくるためのやつ
pub fn news_rss_fetch(
    news_vec: &[NewsRss],
    errors: &mut Vec<String>,
) -> (Vec<FeedItem>, Vec<Phase1RequestFmt>) {
    let mut feed_item_vec: Vec<FeedItem> = Vec::new();
    let mut phase_1_request_vec: Vec<Phase1RequestFmt> = Vec::new();

    for news in news_vec {
        // 結果をResultで受け取る
        match fetch_single_rss(news) {
            Ok((items, requests)) => {
                feed_item_vec.extend(items);
                phase_1_request_vec.extend(requests);
            }
            Err(e) => {
                // エラー内容を文字列として収集
                errors.push(format!("[genre:{}] Error: {:?}", news.genre, e));
            }
        }

        // サーバ負荷対策で秒数を開ける
        thread::sleep(Duration::from_millis(SLEEP_RSS));
    }

    (feed_item_vec, phase_1_request_vec)
}

// RSSのデータを取得する
fn fetch_single_rss(news: &NewsRss) -> Result<(Vec<FeedItem>, Vec<Phase1RequestFmt>)> {
    // HTTP取得とパース
    // クエスチョンマーク演算子(?)で失敗時即リターン
    let response = reqwest::blocking::get(&news.rss_url)
        .context("Failed to fetch RSS.")?
        .bytes()
        .context("Failed to get bytes from response.")?;

    let channel = Channel::read_from(&response[..]).context("Failed to parse RSS XML")?;

    // 抽出処理 (イテレータを活用)
    let results: Vec<_> = channel
        .items()
        .iter()
        .enumerate()
        .take(RSS_GET_NUM)
        .filter_map(|(i, item)| {
            let id = news.id_start + (i as u16);
            
            // 早期リターン(一つでもNoneならNoneが返る)
            let title = item.title()?;
            let link = item.link()?;
            let desc = item.description()?;

            // HTML要素を純粋なテキストに変換
//            let clean_title = ammonia::clean_text(title);
 //           let clean_desc = ammonia::clean_text(desc);
let clean_title = ammonia::clean_text(title)
        .replace("記事を読む", "")
        .replace("ざっくり言うと", "")
        .trim()
        .to_string();
    let clean_desc = ammonia::clean_text(desc)
        .replace("記事を読む", "")
        .replace("ざっくり言うと", "")
        .trim()
        .to_string();


            Some((
                FeedItem::new(id, news.genre.as_str(), link),
                Phase1RequestFmt{
                    id,
                    genre: news.genre.clone(), 
                    title: clean_title, 
                    description: clean_desc
                }
            ))
        })
        .collect();

    // unzipを使って2つのVecに分解
    let (items, requests) = results.into_iter().unzip();
    
    Ok((items, requests))
}