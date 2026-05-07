/*
controller/llm_request.rs

llmのリクエストを定義するところ
*/
use crate::config::{
    Config, LLM_MODEL_USE, {HTTP_CLIENT, MAX_RETRIES},
};
use crate::controller::date;
use crate::models::dtos::{Phase3ResponseFmt, Phase12ResponseFmt};
// LLMで失敗したときに待つ値
use crate::config::{BACKOFF_FACTOR, SLEEP_LLM_TIME, SLEEP_LLM_TIME_MAX};
use anyhow::Result;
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
    //let data_json = serde_json::to_string_pretty(fmt).unwrap_or_default();
    // 改行や空白を詰め、トークン節約＋データ送信量削減
    let data_json = serde_json::to_string(fmt).unwrap_or_default();

    eprintln!("シリアライズ完了");
    // プロンプト作成
    let prompt = prompt_template
        .replace("{COUNT_DESC}", count_desc)
        .replace("{DATA_JSON}", &data_json);
    eprintln!("プロンプト作成完了！今から質問するよ");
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
// --- 核心的な共通関数（リトライ・モデル切り替え・パース込み） ---
fn execute_llm_task<T, R, F>(
    config: &Config,
    prompt: String,
    phase_label: &str,
    extractor: F,
    errors: &mut Vec<String>,
) -> Result<R>
where
    T: DeserializeOwned,
    F: Fn(T) -> R, // 繰り返し呼ぶ可能性があるため FnOnce ではなく Fn
{
    let body = json!({
        "contents": [{
            "parts": [{
                "text": prompt
            }]
        }],
        "generationConfig": {
            "response_mime_type": "application/json"
        }
    });
    println!("{:#?}", body);
    eprintln!("ボディ作成完了！");
    let mut wait_time = SLEEP_LLM_TIME;
    let mut model_index = 0;

    for i in 1..=MAX_RETRIES {
        // モデル選択
        let current_model = LLM_MODEL_USE
            .get(model_index)
            .copied()
            .or_else(|| LLM_MODEL_USE.first().copied())
            .unwrap();
        eprintln!("モデル選択完了！！");
        let gemini_url = format!(
            //"https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            "https://generativelanguage.googleapis.com/v1/models/{}:generateContent?key={}",
            current_model, config.gemini_api_key
        );
        eprintln!("geminiのURL作成完了！");
        // --- 1. 通信実行 ---
        let fetch_res = HTTP_CLIENT.post(&gemini_url).json(&body).send();
        eprintln!("返信来た！");
        let res_text = match fetch_res {
            Ok(response) => {
                eprintln!("返信来た！OK！");
                let status = response.status();
                if status.is_success() {
                    eprintln!("スタッツは成功！");
                    let res_body: serde_json::Value = response.json().unwrap_or_default();
                    let text = res_body["candidates"][0]["content"]["parts"][0]["text"]
                        .as_str()
                        .map(|s| s.to_string());

                    if let Some(t) = text {
                        eprintln!("ちゃんとした構造だったよ！");
                        t
                    } else {
                        // 通信は成功したが、Geminiが空っぽ、あるいは構造が違う
                        let err_msg = format!(
                            "[{}] 試行 {}/{}: レスポンス構造不正 (model: {})",
                            phase_label, i, MAX_RETRIES, current_model
                        );
                        errors.push(err_msg);
                        model_index += 1; // 次のモデルへ望みを託す
                        wait_next(i as u8, &mut wait_time, &mut model_index);
                        eprintln!(
                            "[{}] 試行 {}/{}: レスポンス構造不正 (model: {})",
                            phase_label, i, MAX_RETRIES, current_model
                        );
                        continue;
                    }
                } else {
                    eprintln!("スタッツはダメだった；；");
                    let err_msg = format!(
                        "[{}] 試行 {}/{}: APIエラー(status: {}, model: {})",
                        phase_label, i, MAX_RETRIES, status, current_model
                    );
                    errors.push(err_msg);
                    if !(status.as_u16() == 429 || status.is_server_error()) {
                        model_index += 1;
                    }
                    wait_next(i as u8, &mut wait_time, &mut model_index);
                    eprintln!(
                        "[{}] 試行 {}/{}: APIエラー(status: {}, model: {})",
                        phase_label, i, MAX_RETRIES, status, current_model
                    );
                    continue;
                }
            }
            Err(e) => {
                errors.push(format!(
                    "[{}] 試行 {}/{}: 通信エラー({:?})",
                    phase_label, i, MAX_RETRIES, e
                ));
                wait_next(i as u8, &mut wait_time, &mut model_index);
                eprintln!(
                    "[{}] 試行 {}/{}: 通信エラー({:?})",
                    phase_label, i, MAX_RETRIES, e
                );
                continue;
            }
        };

        // --- 2. パース実行 ---
        match serde_json::from_str::<T>(&res_text) {
            Ok(dto) => {
                // パース成功！抽出して即座にリターン
                return Ok(extractor(dto));
            }
            Err(e) => {
                // パース失敗。これもモデルのせいにする（次のモデルなら正しいJSONを吐くかもしれない）
                let err_msg = format!(
                    "[{}] 試行 {}/{}: JSONパース失敗 (model: {}): {}",
                    phase_label, i, MAX_RETRIES, current_model, e
                );
                errors.push(err_msg);
                model_index += 1;
                wait_next(i as u8, &mut wait_time, &mut model_index);
            }
        }
    }

    anyhow::bail!("[{}] すべての試行が失敗しました", phase_label)
}

/// 待機とモデル調整の共通化
fn wait_next(i: u8, wait_time: &mut u64, model_index: &mut usize) {
    eprintln!("待機入った！");
    if i >= MAX_RETRIES {
        return;
    }

    eprintln!(
        "--- 試行 {} 失敗: {}ミリ秒待機してリトライします ---",
        i, *wait_time
    );

    // 待機
    thread::sleep(Duration::from_millis(*wait_time));

    // バックオフ更新
    *wait_time = std::cmp::min(
        ((*wait_time as f64) * BACKOFF_FACTOR) as u64,
        SLEEP_LLM_TIME_MAX,
    );

    // モデルの切り替えロジックはここではなく、
    // 呼び出し側の「どんなエラーだったか」で判断させるのがスマートです。
    // (429エラーなら待機時間を伸ばす、JSON不正なら即モデル変更など)
    eprintln!("待機出るよ！");
}
