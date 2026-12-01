# Advent of Code 2026 — 作業ルール

## 構成
- `202612DD/src/main.rs` … Rust の解答 (workspace member, package 名 `day202612DD`)
- `202612DD/docs/index.html` … 日英トグル付きの解説 (1ファイル、アニメーション付きビジュアライズ)
- `202612DD/input.txt`, `202612DD/puzzle.md`, `202612DD/.aoc/` … **gitignore 済み。絶対にコミットしない**
  (AoC の方針: 問題文と入力の再配布禁止)
- `tools/aoc.py` … 取得・提出ツール (`python3 tools/aoc.py` でヘルプ)
- `template/` … 新しい日の雛形

## 2026 は 12 日間 (12/1〜12/12)。毎日 14:00 JST (0:00 EST) 公開。

## 1日分の手順 (自動実行もこれに従う)
1. `python3 tools/aoc.py wait D` → `python3 tools/aoc.py fetch D` (雛形が無ければ自動作成)
2. `D/puzzle.md` を読み、Part 1 を `src/main.rs` に実装。例題を `#[cfg(test)]` に入れて
   `cargo test -p day202612DD` を通す。
3. `python3 tools/aoc.py solve-submit D 1`
   - 終了コード 0=正解, 1=不正解 (too high/low のヒントを読み直して修正), 2=待機要求 (表示された時間待つ)
   - **同じ日に不正解が 3 回続いたら提出をやめて報告する** (総当たり禁止)
4. 正解したら `python3 tools/aoc.py fetch D --force` ではなく `python3 tools/aoc.py fetch D` で
   puzzle.md を更新 (input はキャッシュ) → Part 2 を実装 → テスト → `solve-submit D 2`
5. `docs/index.html` を完成させる:
   - 問題文は転載せず自分の言葉で要約。例題の数値程度の引用は可
   - 日本語と英語を両方書く (`lang="ja"` / `lang="en"` の要素ペア)
   - canvas か SVG で解法の要点をアニメーション化 (例題データを使う。実入力は埋め込まない)
   - Part 1 / Part 2 の考え方、計算量
6. `cargo test --workspace` と `cargo clippy` が通ることを確認
7. コミット: `Day D: <title>` (input.txt / puzzle.md が含まれていないことを `git status` で確認)

## 注意
- AoC サーバーへのリクエストは最小限に (ツールが 3 秒間隔・入力キャッシュ・重複提出防止を行う)
- セッション cookie は `~/.config/aoc/session` にある。内容を表示・ログ出力・コミットしない
