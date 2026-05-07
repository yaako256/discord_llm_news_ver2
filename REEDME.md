# メモ
## 明日やること
1. llm_request.rsを作成。(モデル変更機能や指数バックオフなどに注意。関数をいい感じにやって少なく)
2. lib.rsに一連の流れを示す。
3. configにライブドアニュースを入れて仮実行
4. discord処理を作成
5. mainを作り完成させる。
6. プロンプト再検討

メモ
jsonにシリアライズ & promptに代入はlibでやる


# プロジェクト概要
## プロジェクト名
`discord_LLM_news_ver2`

## プロジェクトの目的
```
discord_LLM_news (ver1)を作ったが、思ったより精度が悪いし、改善点がみられる。
せっかくなら完全にプロジェクトごと作り直してやろう。
```

## Ver1からの主な変更点
* 使用するニュースサイトをYahooニュースからライブドアニュースに。(ライブドアニュースは公にはRSSのURLを公開してないが、RSSフィードなどに登録すると使える隠れURLがあるらしい？)
* エラーハンドリングにanyhowを導入。
* 所有権を渡すことを意識。軽量化へ。
* モデルを途中で変更する設定を追加
* プロンプトを別ファイルに保存。ビルド後に編集できるように。

## ライブドアニュースのRSS-URLメモ
(Gemini君より。そのため確認してから使う。)
```
主要トピックス: [https://news.livedoor.com/topics/rss/top.xml](https://news.livedoor.com/topics/rss/top.xml)

国内: [https://news.livedoor.com/topics/rss/dom.xml](https://news.livedoor.com/topics/rss/dom.xml)

海外: [https://news.livedoor.com/topics/rss/int.xml](https://news.livedoor.com/topics/rss/int.xml)

IT・経済: [https://news.livedoor.com/topics/rss/eco.xml](https://news.livedoor.com/topics/rss/eco.xml)

芸能: [https://news.livedoor.com/topics/rss/ent.xml](https://news.livedoor.com/topics/rss/ent.xml)

スポーツ: [https://news.livedoor.com/topics/rss/spo.xml](https://news.livedoor.com/topics/rss/spo.xml)
```