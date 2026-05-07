/*
controller/date.rs

今の日付を返す関数を定義
*/
// 日付取得用
use chrono::{Datelike, Local};

// 今の日付を取得
pub fn get_date_string() -> String {
    // ローカル時間を取得
    let now = Local::now();

    // 曜日の日本語配列（0=月, 1=火 ... 6=日）
    let weekdays = ["月", "火", "水", "木", "金", "土", "日"];
    // weekday() は 0から始まるインデックスではなく、型を返すので
    // num_days_from_monday() などで数値化する
    let weekday_jp = weekdays[now.weekday().num_days_from_monday() as usize];

    // format! マクロと chrono の format メソッドを組み合わせて出力
    now.format(&format!("%Y年%m月%d日({})", weekday_jp))
        .to_string()
}
