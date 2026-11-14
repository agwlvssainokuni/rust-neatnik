# Intent Capture & Framing — 確認質問

## Sources

- [desc] Initial description: "A1 永続セーフティブレーキを実装する"
- [scope] Workflow-selected scope: `feature`.

> 背景(質問の前提): neatnik の delete ステージには `safety_brake` があり、`enforce: true` のとき、削除対象の件数または合計サイズが閾値を超えると、その回の削除をブロックします。ただし現状は実行のたびに閾値を再評価するだけで、ブロックされた状態は次回実行に引き継がれません(`README.md` の deleteステージ表、`src/delete.rs` の既知の制約コメントによる)。

## Q1. [プロダクト] 解決したい問題

閾値超過で削除がブロックされた翌回の実行で、状況が変わっていなければ(または一時的に閾値内に戻れば)削除が実行されてしまいます。この「永続セーフティブレーキ」で最も解決したい問題はどれですか。

A. 閾値超過は異常の兆候なので、人が確認するまで以降の実行も削除を止めたい
B. 設定ミスや一時的な異常で、翌日以降に大量削除が自動実行されるのを防ぎたい
C. 閾値超過が起きたこと自体を、人が気づかないまま流れてしまうのを防ぎたい
D. Not yet defined(まだ決まっていない)
X. Other (please specify)

[Answer]: D

## Q2. [プロダクト] 想定する利用者と困りごと

このブレーキの発動・解除に関わるのは誰ですか。

A. neatnik を運用に組み込んでいる運用担当者(cron/タスクスケジューラ等で定期実行している人)
B. neatnik を自分で設定・実行する開発者本人のみ
C. 運用担当者と開発者の両方
D. Not yet defined(まだ決まっていない)
X. Other (please specify)

[Answer]: D

## Q3. [プロダクト] 成功の基準 (select all that apply)

この機能が「できた」と言える状態は何ですか(複数選択可)。

A. ブロックが発動した後の実行では、解除されるまで該当の削除が確実に行われない
B. 人が確認した上で、明示的な操作で再開できる
C. ブロック中でも archive/relocate など他のステージは通常どおり動く
D. 発動中であることが、実行ログ(構造化ログ)から後で確認できる
E. Not yet defined(まだ決まっていない)
X. Other (please specify)

[Answer]: A, B, C, D

## Q4. [プロダクト] きっかけ(なぜ今か)

この機能に今取り組む動機はどれに近いですか。

A. 初回リリース時に「既知の制約」として積み残しており、解消したい
B. 実運用で、閾値超過後に再び削除が走った(または走りそうになった)経験がある
C. 今後の安全性強化(公開・配布に向けた品質向上)の一環
D. Not yet defined(まだ決まっていない)
X. Other (please specify)

[Answer]: D

## Q5. [プロダクト] 停止の範囲

ブレーキが発動したとき、どこまで止めるのが望ましいですか。

A. 発動した削除設定(deleteエントリ)だけを止める
B. 発動したジョブ全体の削除を止める
C. すべてのジョブの削除を止める
D. Not yet defined(まだ決まっていない)
X. Other (please specify)

[Answer]: A

## Q6. [プロダクト] 解除のしかた(利用者から見た要望)

ブロックを解除する操作について、どの程度の手間・確実さを望みますか(実現方法は後続の設計で決めます)。

A. 内容を確認したうえで行う、専用の明示的な解除操作がほしい
B. ファイルを1つ消す程度の、簡単な手動操作でよい
C. 設定ファイルを直せば解除されるような形がよい
D. Not yet defined(まだ決まっていない)
X. Other (please specify)

[Answer]: A

## Q7. [プロダクト] 意思決定者と関係者

スコープや優先度を決めるのは誰ですか。また、他に関心を持つ人はいますか。

A. 自分(このプロジェクトのメンテナ)のみが決める。他の関係者は特にいない
B. 自分が決めるが、運用担当者など利用者の意見も参考にする
C. Not identified(特定できていない)
X. Other (please specify)

[Answer]: A

## Q8. [プロダクト] 初版でやらないこと (select all that apply)

今回のスコープは `feature` として決まっています。そのうえで、この初版でやらないことはどれですか(複数選択可)。

A. 通知(メール/Slack 等)の具体実装
B. ブロック発動時の自動復旧・自動解除
C. 世代管理など、ほかのセーフティ機能の追加
D. 解除操作の認可・監査強化
E. None(除外するものは特にない)
X. Other (please specify)

[Answer]: A, B, C, D

## Consolidated Summary Confirmation

Does this all look correct before I generate the artifact?

- Looks correct
- Request changes

[Answer]: Looks correct
