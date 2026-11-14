# Intent Statement — 永続セーフティブレーキ

## Problem Statement

- 依頼内容は「永続セーフティブレーキを実装する」ことである。[desc]
- 解決したい具体的な問題(何が困るのか)は、現時点で未確定である(Not yet defined)。[Q1]

## Target Customer

- 意思決定者は、このプロジェクトのメンテナ本人のみである。[Q7]
- ブロックの発動・解除に関わる利用者(運用担当者か開発者本人か)は、現時点で未確定である(Not yet defined)。[Q2]

## Success Metrics

- ブロックが発動した後の実行では、解除されるまで該当の削除が確実に行われない。[Q3]
- 人が確認した上で、明示的な操作で再開できる。[Q3]
- ブロック中でも、archive/relocate など他のステージは通常どおり動く。[Q3]
- ブロックが発動中であることが、実行ログ(構造化ログ)から後で確認できる。[Q3]

## Initiative Trigger

- 今回この機能に取り組む動機は、現時点で未確定である(Not yet defined)。[Q4]

## Initial Scope Signal

- ワークフローが選んだ作業規模(plan)は `feature` である(workflow-selected)。[scope]
- ブロックを止める範囲は、発動した delete エントリのみである。[Q5]
- 解除は、人が内容を確認したうえで行う専用の明示的な操作として望まれている(実現方法は後続の設計で決める)。[Q6]
- 初版で行わないこと: 通知の具体実装、自動復旧・自動解除、世代管理などほかの安全機能の追加、解除操作の認可・監査強化。[Q8]

## Assumptions & Open Questions

None.
