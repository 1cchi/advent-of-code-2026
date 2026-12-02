#!/usr/bin/env python3
"""Advent of Code 2026 helper: 問題・入力の取得、解答の提出、雛形作成。

標準ライブラリのみで動作します。

  python3 tools/aoc.py new <day>               # 202612DD/ を雛形から作成
  python3 tools/aoc.py fetch <day> [--force]   # puzzle.md と input.txt を取得
  python3 tools/aoc.py status <day>            # 獲得済みの星の数 (0/1/2) を表示
  python3 tools/aoc.py submit <day> <part> <answer>
  python3 tools/aoc.py run <day> <part>        # cargo で解いて答えを表示
  python3 tools/aoc.py solve-submit <day> <part>  # 解いて提出
  python3 tools/aoc.py wait <day>              # 公開時刻 (14:00 JST) まで待機
  python3 tools/aoc.py released                # 公開済みの日の一覧

セッション cookie は次の順で探します:
  1. 環境変数 AOC_SESSION
  2. <repo>/.aoc_session
  3. ~/.config/aoc/session

サーバー負荷に配慮し、入力はキャッシュし、同じ答えの再提出はローカル履歴で防ぎます。
"""
from __future__ import annotations

import datetime as dt
import html
import json
import os
import re
import ssl
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

YEAR = 2026
LAST_DAY = 12  # 2025年以降は12日間 (https://adventofcode.com/2026/about)
BASE = f"https://adventofcode.com/{YEAR}"
ROOT = Path(__file__).resolve().parent.parent
TEMPLATE = ROOT / "template"
USER_AGENT = os.environ.get(
    "AOC_USER_AGENT", "personal-aoc-helper/1.0 (python urllib; low-frequency, cached)"
)
# 公開は毎日 0:00 EST (UTC-5) = 14:00 JST
RELEASE_TZ = dt.timezone(dt.timedelta(hours=-5))
# python.org 版 Python は証明書ストアを持たないことがあるので macOS の CA バンドルも読む
SSL_CTX = ssl.create_default_context()
for _ca in ("/etc/ssl/cert.pem", "/opt/homebrew/etc/ca-certificates/cert.pem"):
    if os.path.exists(_ca):
        SSL_CTX.load_verify_locations(_ca)
MIN_INTERVAL = 3.0  # リクエスト間の最小間隔 (秒)
_last_request = 0.0


# ---------------------------------------------------------------- helpers
def day_dir(day: int) -> Path:
    return ROOT / f"{YEAR}12{day:02d}"


def state_dir(day: int) -> Path:
    d = day_dir(day) / ".aoc"
    d.mkdir(parents=True, exist_ok=True)
    return d


def release_time(day: int) -> dt.datetime:
    return dt.datetime(YEAR, 12, day, 0, 0, 0, tzinfo=RELEASE_TZ)


def is_released(day: int) -> bool:
    return dt.datetime.now(dt.timezone.utc) >= release_time(day)


def session_token() -> str:
    tok = os.environ.get("AOC_SESSION")
    if not tok:
        for p in (ROOT / ".aoc_session", Path.home() / ".config/aoc/session"):
            if p.exists():
                tok = p.read_text().strip()
                break
    if not tok:
        sys.exit(
            "ERROR: session cookie not found. Set AOC_SESSION or write it to "
            "~/.config/aoc/session (see README)."
        )
    return tok


def request(path: str, data: dict | None = None) -> str:
    global _last_request
    wait = MIN_INTERVAL - (time.time() - _last_request)
    if wait > 0:
        time.sleep(wait)
    body = urllib.parse.urlencode(data).encode() if data else None
    req = urllib.request.Request(
        f"{BASE}{path}",
        data=body,
        headers={
            "Cookie": f"session={session_token()}",
            "User-Agent": USER_AGENT,
            **({"Content-Type": "application/x-www-form-urlencoded"} if body else {}),
        },
    )
    try:
        with urllib.request.urlopen(req, timeout=30, context=SSL_CTX) as r:
            _last_request = time.time()
            return r.read().decode()
    except urllib.error.HTTPError as e:
        _last_request = time.time()
        msg = e.read().decode(errors="replace")[:300]
        if e.code == 400 and "log in" in msg.lower():
            sys.exit("ERROR: session cookie is invalid or expired.")
        if e.code == 404:
            sys.exit(f"ERROR: 404 for {path} (not released yet?)")
        sys.exit(f"ERROR: HTTP {e.code} for {path}: {msg}")


def html_to_text(fragment: str) -> str:
    """AoC の <article> を簡易 Markdown に変換する (ローカル閲覧用)。"""
    s = fragment
    s = re.sub(r"<h2[^>]*>(.*?)</h2>", r"\n## \1\n", s, flags=re.S)
    s = re.sub(r"<pre><code>(.*?)</code></pre>", lambda m: "\n```\n" + m.group(1) + "```\n", s, flags=re.S)
    s = re.sub(r"<code><em>(.*?)</em></code>", r"**`\1`**", s, flags=re.S)
    s = re.sub(r"<em[^>]*>(.*?)</em>", r"**\1**", s, flags=re.S)
    s = re.sub(r"<code>(.*?)</code>", r"`\1`", s, flags=re.S)
    s = re.sub(r"<li>", "- ", s)
    s = re.sub(r"</p>|</li>|</ul>", "\n", s)
    s = re.sub(r'<a href="([^"]+)"[^>]*>(.*?)</a>', r"[\2](\1)", s, flags=re.S)
    s = re.sub(r"<[^>]+>", "", s)
    return html.unescape(s).strip() + "\n"


def stars_from_page(page: str) -> int:
    return len(re.findall(r"Your puzzle answer was", page))


def known_answers(page: str) -> list[str]:
    return re.findall(r"Your puzzle answer was <code>(.*?)</code>", page)


# ---------------------------------------------------------------- commands
def cmd_new(day: int) -> Path:
    d = day_dir(day)
    if (d / "Cargo.toml").exists():
        print(f"{d.name} already exists")
        return d
    date = f"{YEAR}12{day:02d}"
    subs = {"{{DATE}}": date, "{{DAY}}": str(day)}

    def render(src: Path, dst: Path) -> None:
        text = src.read_text()
        for k, v in subs.items():
            text = text.replace(k, v)
        dst.parent.mkdir(parents=True, exist_ok=True)
        dst.write_text(text)

    render(TEMPLATE / "Cargo.toml.tmpl", d / "Cargo.toml")
    render(TEMPLATE / "src/main.rs", d / "src/main.rs")
    render(TEMPLATE / "docs/index.html", d / "docs/index.html")
    print(f"created {d.relative_to(ROOT)}")
    return d


def cmd_fetch(day: int, force: bool = False) -> None:
    if not is_released(day):
        sys.exit(f"Day {day} is not released yet ({release_time(day).astimezone()}).")
    d = day_dir(day)
    if not (d / "Cargo.toml").exists():
        cmd_new(day)
    page = request(f"/day/{day}")
    articles = re.findall(r"<article[^>]*>(.*?)</article>", page, flags=re.S)
    md = f"<!-- https://adventofcode.com/{YEAR}/day/{day} — do not commit -->\n"
    md += "\n\n".join(html_to_text(a) for a in articles)
    answers = known_answers(page)
    if answers:
        md += "\n\n## Accepted answers\n" + "\n".join(
            f"- Part {i + 1}: `{a}`" for i, a in enumerate(answers)
        )
    (d / "puzzle.md").write_text(md)
    (state_dir(day) / "status.json").write_text(
        json.dumps({"stars": stars_from_page(page), "answers": answers})
    )
    print(f"puzzle.md updated ({len(articles)} part(s) visible, {stars_from_page(page)} star(s))")

    inp = d / "input.txt"
    if inp.exists() and inp.stat().st_size > 0 and not force:
        print("input.txt cached")
    else:
        inp.write_text(request(f"/day/{day}/input"))
        print(f"input.txt saved ({inp.stat().st_size} bytes)")


def cmd_status(day: int) -> int:
    page = request(f"/day/{day}")
    n = stars_from_page(page)
    (state_dir(day) / "status.json").write_text(
        json.dumps({"stars": n, "answers": known_answers(page)})
    )
    print(n)
    return n


def cmd_submit(day: int, part: int, answer: str) -> int:
    """終了コード: 0=正解/既に正解済み, 1=不正解, 2=待機が必要, 3=その他"""
    answer = answer.strip()
    if not answer:
        sys.exit("ERROR: empty answer")
    log_path = state_dir(day) / "submissions.json"
    log = json.loads(log_path.read_text()) if log_path.exists() else []
    for e in log:
        if e["part"] == part and e["answer"] == answer:
            print(f"Already submitted {answer!r} for part {part}: {e['result']} — not resubmitting.")
            return 0 if e["result"] == "correct" else 1
    if any(e["part"] == part and e["result"] == "correct" for e in log):
        print(f"Part {part} already solved.")
        return 0

    page = request(f"/day/{day}/answer", {"level": str(part), "answer": answer})
    m = re.search(r"<article[^>]*>(.*?)</article>", page, flags=re.S)
    text = html_to_text(m.group(1)) if m else page[:500]
    hint = ""
    if "That's the right answer" in text:
        result, code = "correct", 0
    elif "not the right answer" in text:
        result, code = "wrong", 1
        if "too high" in text:
            hint = "too high"
        elif "too low" in text:
            hint = "too low"
    elif "answer too recently" in text:
        w = re.search(r"You have (.*?) left to wait", text)
        print(f"RATE LIMITED: wait {w.group(1) if w else '?'}")
        return 2
    elif "Did you already complete it" in text or "don't seem to be solving the right level" in text:
        print("Already completed (or wrong level).")
        return 0
    else:
        print("UNKNOWN RESPONSE:\n" + text)
        return 3

    log.append({
        "part": part, "answer": answer, "result": result, "hint": hint,
        "time": dt.datetime.now().isoformat(timespec="seconds"),
    })
    log_path.write_text(json.dumps(log, indent=2))
    print(f"{result.upper()}{' (' + hint + ')' if hint else ''}: part {part} = {answer}")
    print(text.split("\n")[0][:300])
    return code


def cmd_run(day: int, part: int) -> str:
    out = subprocess.run(
        ["cargo", "run", "--quiet", "--release", "-p", f"day{YEAR}12{day:02d}", "--", str(part)],
        cwd=ROOT, capture_output=True, text=True,
    )
    if out.returncode != 0:
        sys.stderr.write(out.stderr)
        sys.exit(f"ERROR: cargo run failed (part {part})")
    ans = out.stdout.strip().splitlines()[-1].strip()
    print(ans)
    return ans


def cmd_wait(day: int) -> None:
    while not is_released(day):
        left = (release_time(day) - dt.datetime.now(dt.timezone.utc)).total_seconds()
        print(f"waiting {int(left)}s for day {day} ...", flush=True)
        time.sleep(min(max(left, 1) + 2, 300))
    print(f"Day {day} released.")


def main(argv: list[str]) -> int:
    if not argv:
        print(__doc__)
        return 1
    cmd, *rest = argv
    force = "--force" in rest
    rest = [r for r in rest if r != "--force"]

    def day_arg() -> int:
        d = int(rest[0])
        if not 1 <= d <= LAST_DAY:
            sys.exit(f"day must be 1..{LAST_DAY}")
        return d

    if cmd == "new":
        cmd_new(day_arg())
    elif cmd == "fetch":
        cmd_fetch(day_arg(), force)
    elif cmd == "status":
        cmd_status(day_arg())
    elif cmd == "submit":
        return cmd_submit(day_arg(), int(rest[1]), rest[2])
    elif cmd == "run":
        cmd_run(day_arg(), int(rest[1]))
    elif cmd == "solve-submit":
        d, p = day_arg(), int(rest[1])
        return cmd_submit(d, p, cmd_run(d, p))
    elif cmd == "wait":
        cmd_wait(day_arg())
    elif cmd == "released":
        print(" ".join(str(d) for d in range(1, LAST_DAY + 1) if is_released(d)))
    else:
        print(__doc__)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
