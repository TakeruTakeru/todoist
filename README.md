# todoist

Rust製チーム向けTodo管理CLI。LLMツールとしての利用に最適化。

## インストール

```bash
cargo install --path .
```

## 使い方

```bash
# 初期化
td init

# Todo追加
td add "ご飯を作る"
td add "Weekly report" --schedule "0 9 * * 1" --assignee "Alice" --priority high
td add "Review PR" --tag "work,urgent"

# 一覧表示
td list                    # 未完了のみ
td list --all              # 全て
td list --assignee "Alice" # 担当者でフィルタ
td list --tag "work"       # タグでフィルタ

# 完了/未完了
td done 1
td undone 1

# 編集
td edit 1 --title "Make dinner"
td edit 1 --priority low

# 削除
td delete 1
```

## 出力形式

LLM向けにトークン効率の良いコンパクト形式がデフォルト:

```
1|ご飯を作る|pending|!|home,cooking
2|レポート作成|done|-|work
```

形式: `id|title|status|priority|tags`
- priority: `!` (high), `-` (medium), `.` (low)

JSON形式も利用可能:
```bash
td list --format json
```

## 設定

`~/.config/todoist/config.toml`:

```toml
db_path = "~/.local/share/todoist/todos.db"

[output]
format = "compact"  # compact, json, table
```
