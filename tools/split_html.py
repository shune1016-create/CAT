#!/usr/bin/env python3
"""CAT.html (웹 번역기 한 파일) → 앱용 web/index.html + database/cat-core.CAT

  python3 tools/split_html.py CAT.html --version 2026.12.15

- 데이터 <script type="application/json" id="d-..."> 다섯 개는 .CAT 데이터베이스(zip)로 뺀다.
- 그 뒤의 엔진 <script> 들은 type="text/cat-deferred" 로 바꿔 두고,
  web/boot.js 가 데이터베이스를 읽어 d-... 태그를 다시 만든 다음 차례대로 실행한다.
"""
import argparse, json, re, sys, zipfile, datetime, pathlib

DATA_IDS = ["d-bleas", "d-vocab", "d-gen_data", "d-words", "d-tax"]

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("html")
    ap.add_argument("--version", required=True, help="데이터베이스 버전, 예: 2026.12.15")
    ap.add_argument("--out", default=".")
    a = ap.parse_args()
    root = pathlib.Path(a.out)
    s = open(a.html, encoding="utf-8").read()

    data = {}
    def grab(m):
        data[m.group(1)] = m.group(2)
        return ""
    s = re.sub(r'<script type="application/json" id="(d-[a-z_]+)">(.*?)</script>\n?', grab, s, flags=re.S)
    missing = [k for k in DATA_IDS if k not in data]
    if missing:
        sys.exit("데이터 태그가 없음: %s" % missing)

    # 한글 글꼴을 앱에 들어 있는 Paperlogy 로 (web/fonts/fonts.css)
    s = s.replace('"IBM Plex Sans KR"', '"Paperlogy", "IBM Plex Sans KR"')
    s = s.replace("<style>", '<link rel="stylesheet" href="fonts/fonts.css">\n<style>', 1)

    # 데이터 태그가 있던 자리 뒤의 엔진 스크립트들은 나중에 실행
    first = s.find("var Bleas = GFGrammar.fromPack")
    if first < 0:
        sys.exit("엔진 시작 지점을 못 찾음")
    cut = s.rfind("<script>", 0, first)
    head, tail = s[:cut], s[cut:]
    n = tail.count("<script>")
    tail = tail.replace("<script>", '<script type="text/cat-deferred">')
    boot = '<script src="app.js"></script>\n<script src="boot.js"></script>\n'
    s = head + boot + tail
    (root / "web").mkdir(exist_ok=True)
    (root / "web/index.html").write_text(s, encoding="utf-8")

    manifest = {
        "format": 1,
        "id": "cat-core",
        "kind": "core",
        "name": "CAT 기본 데이터베이스 (블레아스어·리스펠로나트·표준 네티어·타크데어)",
        "version": a.version,
        "built": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "files": {k: k[2:] + ".json" for k in DATA_IDS},
    }
    (root / "database").mkdir(exist_ok=True)
    with zipfile.ZipFile(root / "database/cat-core.CAT", "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        z.writestr("manifest.json", json.dumps(manifest, ensure_ascii=False, indent=2))
        for k in DATA_IDS:
            json.loads(data[k])  # 깨진 JSON 이면 여기서 멈춤
            z.writestr(manifest["files"][k], data[k])
    print("web/index.html: 엔진 스크립트 %d개 지연 실행" % n)
    print("database/cat-core.CAT:", (root / "database/cat-core.CAT").stat().st_size, "bytes, version", a.version)

if __name__ == "__main__":
    main()
