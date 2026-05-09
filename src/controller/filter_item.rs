/*
controller/filter_item.rs

idのリストでフィルタをかけ、欲しい要素だけ抽出する。
ついでに本文を取得したりする。
*/
use crate::config::{HTTP_CLIENT, NEWS_BODY_TAG, NEWS_TITLE_TAG, SLEEP_NEWS_BODY};
use crate::models::dtos::{Phase2RequestFmt, Phase3RequestFmt};
use crate::models::news::FeedItem;

// エラーハンドリング用
use anyhow::{Context, Result, anyhow};
// HTMLセレクタ作成用
use scraper::{Html, Selector};
// idの高速解析用？
use std::collections::HashSet;
// HTMLを純粋なテキストにするよう
use ammonia;
use ammonia::Builder;
// サーバ負荷対策で待つために使う
use std::{thread, time::Duration};

// idでフィルターかけて、2回目のLMMリクエストのフォーマットにする
// ここでついでにHTTMPリクエストして本文を取得してる。
pub fn filter_feed_items(
    feed_items: Vec<FeedItem>,
    id_list: &[u16],
    errors: &mut Vec<String>,
) -> Result<Vec<Phase2RequestFmt>> {
    // IDをHashSetに変換（高速検索用）
    let id_set: HashSet<u16> = id_list.iter().cloned().collect();

    // セレクタを事前にパース
    let title_sel = Selector::parse(NEWS_TITLE_TAG)
        .map_err(|e| anyhow::anyhow!("Title selector parse error: {:?}", e))?;
    let body_sel = Selector::parse(NEWS_BODY_TAG)
        .map_err(|e| anyhow::anyhow!("Body selector parse error: {:?}", e))?;

    let results = feed_items
        .into_iter()
        .filter(|item| id_set.contains(&item.id))
        .filter_map(|item| {
            let item_id = item.id;
            match fetch_and_parse(item, &title_sel, &body_sel) {
                Ok(req_fmt) => {
                    // サーバ負荷対策でSleep
                    thread::sleep(Duration::from_millis(SLEEP_NEWS_BODY));
                    Some(req_fmt)
                }
                Err(e) => {
                    // {:#?} で "Failed to send request" + "Caused by..." の階層構造を取得
                    // trim() で前後の不要な空白・改行を消す
                    // replace("\n\n", "\n") で、メッセージと Caused by の間の空行を詰める
                    let error_detail = format!("{:#?}", e).trim().replace("\n\n", "\n");

                    // 最後に \n を足して、次のエラーとの間だけ 1行空くようにする
                    errors.push(format!("ID {}: {}\n", item_id, error_detail));
                    errors.push(format!("ID {}: {}\n", item_id, error_detail));
                    None
                }
            }
        })
        .collect::<Vec<_>>();
    Ok(results)
}

/// 1つの記事を取得して解析する補助関数
fn fetch_and_parse(
    item: FeedItem, // 参照ではなく所有権を受け取る
    title_sel: &Selector,
    body_sel: &Selector,
) -> Result<Phase2RequestFmt> {
    // HTTPリクエスト
    let response = HTTP_CLIENT
        .get(&item.link)
        .send()
        .with_context(|| "Failed to send request")?;

    // ステータスコードのチェック (404や500をエラーとして扱う)
    if !response.status().is_success() {
        return Err(anyhow!("HTTP Status Error: {}", response.status()));
    }
    let html_text = response.text().context("Failed to get text")?;

    // HTMLパース
    let document = Html::parse_document(&html_text);
    let cleaner = Builder::empty();

    // タイトル抽出。空白をトリミングする処理を追加
    let title = document
        .select(title_sel)
        .next()
        .map(|el| {
            // テキスト片をそれぞれトリミングして、1つのスペースで繋ぐ
            let text = el
                .text()
                .map(|t| t.trim())
                .filter(|t| !t.is_empty())
                .collect::<Vec<_>>()
                .join(" ");

            // ammoniaで、<を&gt;にしたりする（タグ除去）
            cleaner.clean(&text).to_string()
            // HTML要素を消す。
            //html_escape::decode_html_entities(&clean_text).into_owned()
        })
        .filter(|s| !s.is_empty())
        .context("Title element not found or empty")?;

    // 本文抽出: inner_html -> ammonia の流れを維持（一番確実）
    let body_html = document
        .select(body_sel)
        .next()
        .map(|el| {
            let text = el.inner_html();

            // ammoniaで、<を&gt;にしたりする（タグ除去）
            //let clean_text =
            cleaner.clean(&text).to_string()
            // HTML要素を消す。
            //html_escape::decode_html_entities(&clean_text).into_owned()
        })
        .context("Body element not found")?;

    // HTMLタグ除去と空白整理
    //let body_text = ammonia::clean_text(&body_html);
    //let body_text = ammonia::clean(&body_html);
    // 連続する空白・改行を整理（正規表現を使わないシンプルな方法）
    let cleaned_contents = body_html.split_whitespace().collect::<Vec<_>>().join(" ");

    // 所有権を移動させて生成
    Ok(Phase2RequestFmt {
        id: item.id,
        genre: item.genre,
        title,
        contents: cleaned_contents,
    })
}

/// 2回目の選別から最後のリクエストのフォーマットにする関数。
pub fn filter_second_items(
    feed_items: Vec<Phase2RequestFmt>,
    id_list: &[u16],
) -> Vec<Phase3RequestFmt> {
    // id_list を HashSet に変換して検索を高速化
    let id_set: HashSet<u16> = id_list.iter().cloned().collect();

    // Phase3RequestFmtにformat
    feed_items
        .into_iter() // 所有権を移動させながらループを回す
        .filter(|item| id_set.contains(&item.id))
        .map(|item| item.into_phase_3_request_fmt())
        .collect()
}
