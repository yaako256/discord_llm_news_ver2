

fn aa(){


let final_requests: Vec<LLMRequestFmtFinal> = feed_items
    .into_iter() // 所有権を移動させながらループを回す
    .filter(|item| id_set.contains(&item.id))
    .map(|item| item.into_llm_request()) // cloneが発生せず、メモリが移動するだけ
    .collect();
}