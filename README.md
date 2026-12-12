# advent-of-code-2026

[Advent of Code 2026](https://adventofcode.com/2026) の解答 (Rust) と日英の解説。
2026 年は **12/1〜12/12 の 12 日間**、毎日 **14:00 JST** に公開されます。

| Day | 解答 | 解説 | 星 |
|----:|------|------|----|
| 1 | [src](20261201/src/main.rs) | [docs](20261201/docs/index.html) | ⭐⭐ |
| 2 | [src](20261202/src/main.rs) | [docs](20261202/docs/index.html) | ⭐⭐ |
| 3 | [src](20261203/src/main.rs) | [docs](20261203/docs/index.html) | ⭐⭐ |
| 4 | [src](20261204/src/main.rs) | [docs](20261204/docs/index.html) | ⭐⭐ |
| 5 | [src](20261205/src/main.rs) | [docs](20261205/docs/index.html) | ⭐⭐ |
| 6 | [src](20261206/src/main.rs) | [docs](20261206/docs/index.html) | ⭐⭐ |
| 7 | [src](20261207/src/main.rs) | [docs](20261207/docs/index.html) | ⭐⭐ |
| 8 | [src](20261208/src/main.rs) | [docs](20261208/docs/index.html) | ⭐⭐ |
| 9 | [src](20261209/src/main.rs) | [docs](20261209/docs/index.html) | ⭐⭐ |
| 10 | [src](20261210/src/main.rs) | [docs](20261210/docs/index.html) | ⭐⭐ |
| 11 | [src](20261211/src/main.rs) | [docs](20261211/docs/index.html) | ⭐⭐ |
| 12 | [src](20261212/src/main.rs) | [docs](20261212/docs/index.html) | ⭐⭐ |

## 構成

```
Cargo.toml            # workspace (202612* を自動で member に)
202612DD/
  src/main.rs         # 解答。cargo run --release -p day202612DD -- [1|2]
  docs/index.html     # 解説 (日本語/English トグル、アニメーション付き)
  input.txt           # 入力 (gitignore)
  puzzle.md           # 問題文のローカルコピー (gitignore)
tools/aoc.py          # 取得・提出ツール (Python 標準ライブラリのみ)
template/             # 新しい日の雛形
CLAUDE.md             # 1 日分の作業手順 (自動実行もこれに従う)
```

問題文と入力は AoC の方針 ([About](https://adventofcode.com/2026/about)) に従いコミットしません。

## セットアップ

1. ブラウザで adventofcode.com にログインし、開発者ツールで cookie `session` の値をコピー
2. 保存 (このファイル以外には書かない):
   ```bash
   mkdir -p ~/.config/aoc && pbpaste > ~/.config/aoc/session && chmod 600 ~/.config/aoc/session
   ```
3. macOS で Rust のリンクに必要な Xcode ライセンスへ同意 (未同意の場合のみ):
   ```bash
   sudo xcodebuild -license
   ```

## 使い方

```bash
python3 tools/aoc.py fetch 2            # 雛形作成 + 問題・入力の取得
cargo test -p day20261202
python3 tools/aoc.py solve-submit 2 1   # Part 1 を解いて提出
python3 tools/aoc.py fetch 2            # Part 2 の問題文を取得
python3 tools/aoc.py solve-submit 2 2
```

`submit` は同じ答えの再提出をローカル履歴 (`202612DD/.aoc/submissions.json`) で防ぎ、
リクエスト間隔を 3 秒以上空けます。

## 自動実行

Claude デスクトップアプリの定期タスク「AoC 2026 毎日自動解答」が 12/1〜12/12 の 14:05 に起動し、
`CLAUDE.md` の手順で 取得 → 実装 → 提出 → 解説作成 → commit/push を行います。
アプリが起動していない時刻は、次回起動時に実行されます。
