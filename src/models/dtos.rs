/*
models/dtos.rs

LLMのDTOを定義
*/
// 未使用だよっていう注意をなくしてくれるやつ
#![allow(dead_code)]

// シリアライズ用
use serde::{Serialize,Deserialize};

// --- リクエスト用の型 ---
#[derive(Debug,Serialize)]
pub struct Phase1RequestFmt {
    pub id: u16,
    pub genre: String,
    pub title: String,
    pub description: String,
}

#[derive(Debug,Serialize)]
pub struct Phase2RequestFmt {
    pub id: u16,
    pub genre: String,
    pub title: String,
    pub contents: String,
}
impl Phase2RequestFmt {
    // 処理速度を考慮し、所有権ごと移す！
    pub fn into_phase_3_request_fmt(self) -> Phase3RequestFmt{
        Phase3RequestFmt {
            genre: self.genre,
            title: self.title,
            contents: self.contents,
        }
    }
}

#[derive(Debug,Serialize)]
pub struct Phase3RequestFmt {
    pub genre: String,
    pub title: String,
    pub contents: String,
}

// --- レスポンス用の型 ---
// 1回と2回目のリクエストで使う。
// idだけを保持する
#[derive(Debug,Deserialize)]
pub struct Phase12ResponseFmt {
    pub id: Vec<u16>,
}

// テキストだけを保持する
#[derive(Debug,Deserialize)]
pub struct Phase3ResponseFmt {
    pub contents: String,
}