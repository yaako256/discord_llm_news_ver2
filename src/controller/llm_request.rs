/*
controller/llm_request.rs

llmのリクエストを定義するところ
*/
use crate::config::{
    Config, LLM_MODEL_USE, {LLM_THINK_TIMEOUT, MAX_RETRIES},
};
use crate::controller::date;
use crate::models::dtos::{Phase3ResponseFmt, Phase12ResponseFmt};
// LLMで失敗したときに待つ値
use crate::config::{BACKOFF_FACTOR, SLEEP_LLM_TIME, SLEEP_LLM_TIME_MAX};
use anyhow::{Context, Result};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::json;
use std::{thread, time::Duration};

// --- 公開API ---
pub fn phase_1_2_request<T: Serialize>(
    phase_label: &str,
    prompt_template: &str,
    count_desc: &str,
    fmt: &[T],
    config: &Config,
    errors: &mut Vec<String>,
) -> Result<Vec<u16>> {
    // 構造体をシリアライズ
    let data_json = serde_json::to_string_pretty(fmt).unwrap_or_default();

    // プロンプト作成
    let prompt = prompt_template
        .replace("{COUNT_DESC}", count_desc)
        .replace("{DATA_JSON}", &data_json);

    // LLMにリクエスト
    execute_llm_task::<Phase12ResponseFmt, Vec<u16>, _>(
        config,
        prompt,
        phase_label,
        |res| res.id,
        errors,
    )
}

pub fn phase_3_request<T: Serialize>(
    prompt_template: &str,
    fmt: &[T],
    config: &Config,
    errors: &mut Vec<String>,
) -> Result<String> {
    // 構造体をシリアライズ
    let data_json = serde_json::to_string_pretty(fmt).unwrap_or_default();
    // 今日の日付を取得
    let date_string = date::get_date_string();

    // プロンプト作成
    let prompt = prompt_template
        .replace("{DATE}", &date_string)
        .replace("{DATA_JSON}", &data_json);

    // LLMにリクエスト
    execute_llm_task::<Phase3ResponseFmt, String, _>(
        config,
        prompt,
        "Phase3",
        |res| res.contents,
        errors,
    )
}

// --- 核心的な共通関数 ---
fn execute_llm_task<T, R, F>(
    config: &Config,
    prompt: String,
    phase_label: &str,
    extractor: F,
    errors: &mut Vec<String>,
) -> Result<R>
where
    T: DeserializeOwned, // デシリアライズ対象（DTO型）
    F: FnOnce(T) -> R,   // DTOから必要な値を取り出すクロージャ
{
    // llm_request 内で発生したリトライエラーなどは、この中で errors に蓄積される
    let res_text = llm_request(prompt, config, phase_label, errors)
        .with_context(|| format!("{} フェーズの最終リトライに失敗", phase_label))?;

    let dto: T = serde_json::from_str(&res_text).map_err(|e| {
        let msg = format!("[{}] JSONパース失敗: {}", phase_label, e);
        errors.push(msg.clone());
        anyhow::anyhow!(msg)
    })?;

    Ok(extractor(dto))
}

// --- ユーティリティ ---
fn llm_request(
    prompt: String,
    config: &Config,
    phase_label: &str,
    errors: &mut Vec<String>,
) -> Result<String> {
    // HTTPクライアント作成
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(LLM_THINK_TIMEOUT))
        .build()
        .context("HTTPクライアントの生成失敗")?;

    // Body作成
    let body = json!({
        "contents": [{"parts": [{"text": prompt}]}],
        "generationConfig": { "response_mime_type": "application/json" }
    });

    // 待ち時間
    let mut wait_time = SLEEP_LLM_TIME;
    // 使用するモデルのインデックス
    let mut model_index = 0;

    for i in 1..=MAX_RETRIES {
        // 現在の試行で使用するモデルを選択
        let current_model = LLM_MODEL_USE
            .get(model_index)
            .copied()
            .unwrap_or(config.gemini_model.as_str());

        let gemini_url = format!(
            "https://generativelanguage.googleapis.com/v1beta/{}:generateContent?key={}",
            current_model, config.gemini_api_key
        );

        match client.post(&gemini_url).json(&body).send() {
            Ok(response) => {
                let status = response.status();
                if status.is_success() {
                    let res_body: serde_json::Value =
                        response.json().context("レスポンスJSONのデコード失敗")?;

                    let text = res_body["candidates"][0]["content"]["parts"][0]["text"]
                        .as_str()
                        .with_context(|| format!("[{}] レスポンス構造不正", phase_label))?;

                    return Ok(text.to_string());
                }

                let err_msg = format!(
                    "[{}] 試行 {}/{}: APIエラー(status: {}, model: {})",
                    phase_label, i, MAX_RETRIES, status, current_model
                );
                errors.push(err_msg.clone());

                // 429(レート制限)や5xx(サーバーエラー)以外はリトライせずモデル変更を検討
                if !(status.as_u16() == 429 || status.is_server_error()) {
                    model_index += 1; // 次のモデルへ
                }
            }
            Err(e) => {
                let err_msg = format!(
                    "[{}] 試行 {}/{}: 通信エラー({:?}, model: {})",
                    phase_label, i, MAX_RETRIES, e, current_model
                );
                errors.push(err_msg);
            }
        }

        // リトライの準備
        if i < MAX_RETRIES {
            // 回数の半分を超えたら強制的にモデルを切り替えてみる（「賢い人」がダメな場合を考慮）
            if i == MAX_RETRIES / 2 && model_index < LLM_MODEL_USE.len() - 1 {
                model_index += 1;
            }

            thread::sleep(Duration::from_secs(wait_time));
            wait_time = std::cmp::min(
                ((wait_time as f64) * BACKOFF_FACTOR) as u64,
                SLEEP_LLM_TIME_MAX,
            );
        }
    }

    anyhow::bail!("[{}] 最大リトライ回数到達により中断", phase_label)
}
