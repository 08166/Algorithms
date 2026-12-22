# CS Visualized (정보처리 시각화)

정보처리산업기사 범위의 컴퓨터 과학 개념을 동작 다이어그램으로 설명하는 정적 사이트입니다. 영어가 기본이고 한국어로 바꿀 수 있습니다. Rust(Leptos)를 WASM으로 빌드합니다.

## 배포

`main`에 푸시하면 GitHub Actions가 빌드해서 GitHub Pages에 올립니다. 이 폴더가 바뀔 때만 실행됩니다.
처음 한 번만 저장소의 Settings > Pages > Source를 **GitHub Actions**로 바꿔 주세요.

## 내 컴퓨터에서 미리 보기

```bash
rustup target add wasm32-unknown-unknown   # 처음 한 번, Rust 1.88 이상
brew install trunk                         # 처음 한 번
trunk serve --open
```

## 레슨 추가

1. `lessons/`에 JSON 파일을 만듭니다. 기존 레슨을 복사해서 고치면 됩니다.
2. `lessons/course.json`의 과목에 같은 `id`가 있는지 확인합니다.
3. `src/content.rs`의 `FILES`에 한 줄을 추가합니다.
4. `cargo test`로 오타와 번역 누락을 확인합니다.

화면에 보이는 문구는 `{"en": "...", "ko": "..."}`로 적습니다. 두 언어가 같으면 문자열 하나로 적어도 됩니다. 버튼 같은 공통 문구는 `lessons/ui.json`에 있습니다.

레슨은 단계(`steps`)로, 단계는 차례로 재생되는 장면(`frames`)으로 이루어집니다. 장면에는 토큰의 위치(`at`)와 말풍선(`notes`)을 적습니다. `source`에는 대조할 교재의 위치를 적습니다.

## 코드 구조

| 파일 | 맡은 일 |
|---|---|
| `src/model.rs` | 학습 내용의 형식 |
| `src/content.rs` | JSON 읽기, 언어 선택, 내용 검사 |
| `src/browser.rs` | 주소창과 브라우저 저장소 |
| `src/player.rs` | 장면 재생, 일시 정지, 다시 보기 |
| `src/theme.rs` | 색 |
| `src/scene.rs` | 입체 다이어그램 |
| `src/header.rs`, `src/menu.rs`, `src/lesson.rs`, `src/pages.rs` | 화면 |
| `src/icon.rs` | 아이콘 |
| `src/main.rs` | 전체 조립 |

글꼴은 JetBrains Mono(SIL Open Font License, `fonts/OFL.txt`)입니다.
