# CAT — Conlang Automatic Translator (앱)

블레아스어 · 리스펠로나트 · 표준 네티어 · 한국어 · 영어 번역기 CAT 의 Windows / Android 앱.

## 설치

[Releases](https://github.com/shune1016-create/CAT/releases/latest) 에서

- **Windows**: `CAT_x.y.z_x64-setup.exe` 를 실행 → Program Files 에 설치, 바탕화면 바로가기 생성.
  새 버전이 나오면 앱이 켜질 때 알려 주고, "지금 업데이트"를 누르면 알아서 설치하고 다시 켜져요.
- **Android**: `CAT_x.y.z_android.apk` 를 휴대폰에서 내려받아 설치.

## 언어 데이터베이스 (.CAT)

- `.CAT` 파일은 번역에 쓰는 사전·문법 데이터예요 (zip 안에 `manifest.json` + JSON 데이터).
- Windows 에서 `.CAT` 파일을 **더블클릭**하면 CAT 이 열리면서 설치 폴더의 `database` 폴더로 복사되고 바로 적용돼요.
- 앱 왼쪽 위 표의 **.CAT 가져오기**로 넣을 수도 있어요 (Android 는 이 방법).
- 같은 id 의 데이터베이스가 여러 개 있으면 버전이 가장 높은 것을 써요.

## 만드는 법 (개발용)

```
python3 tools/split_html.py CAT.html --version 2026.12.15   # 웹 번역기 → web/index.html + database/cat-core.CAT
npm ci && npx tauri build                                    # 지금 컴퓨터용 빌드
```

새 버전 내기: `src-tauri/tauri.conf.json`·`src-tauri/Cargo.toml`·`package.json` 의 version 을 올리고,
커밋한 뒤 `v<버전>` 태그를 올리면 GitHub Actions(.github/workflows/release.yml)가 Windows 설치 파일, 업데이트 파일, apk, .CAT 를 릴리스에 올려요.
필요한 시크릿: `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`.
