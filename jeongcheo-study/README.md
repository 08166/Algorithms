# CS Visualized (정보처리 시각화)

정보처리산업기사 범위의 컴퓨터 과학 개념을 동작 다이어그램으로 설명하는 정적 사이트입니다. 영어가 기본이고 한국어로 바꿀 수 있습니다. Rust(Leptos)를 WASM으로 빌드합니다.

## 배포

`main`에 푸시하면 GitHub Actions가 빌드해서 GitHub Pages에 올립니다. 이 폴더가 바뀔 때만 실행됩니다.
처음 한 번만 저장소의 Settings > Pages > Source를 **GitHub Actions**로 바꿔 주세요.

## 내 컴퓨터에서 미리 보기

```bash
docker compose up -d   # 이 폴더에서 실행. 주소: http://localhost:8085
```

처음에는 이미지를 받고 컴파일하느라 몇 분 걸립니다. 파일을 고치면 다시 빌드해 화면에 반영합니다. 진행 상황은 `docker compose logs -f`, 끄기는 `docker compose down`입니다.

Docker 없이 실행하려면 Rust 1.88 이상과 Trunk를 설치합니다.

```bash
rustup target add wasm32-unknown-unknown
brew install trunk
trunk serve --open
```

## 레슨 추가

1. `lessons/`에 JSON 파일을 만듭니다. 기존 레슨을 복사해서 고치면 됩니다.
2. `lessons/course.json`의 `titles`에 이름을 적고, `exams`에서 그 레슨이 나올 시험의 과목에 `id`를 넣습니다. 레슨 파일 하나를 두 시험이 함께 씁니다.
3. `src/content.rs`의 `FILES`에 한 줄을 추가합니다.
4. `cargo test`로 오타와 번역 누락을 확인합니다.

화면에 보이는 문구는 `{"en": "...", "ko": "..."}`로 적습니다. 두 언어가 같으면 문자열 하나로 적어도 됩니다. 버튼 같은 공통 문구는 `lessons/ui.json`에 있습니다.

같은 JSON을 글 화면(`src/reading.rs`)과 다이어그램 화면(`src/lesson.rs`)이 함께 읽으므로 내용은 한 번만 적습니다.

레슨은 단계(`steps`)로, 단계는 차례로 재생되는 장면(`frames`)으로 이루어집니다. 장면에는 토큰의 위치(`at`)와 말풍선(`notes`)을 적습니다.

## 기출문제 추가

문제는 원본 PDF를 고치지 않고 보여 줍니다. 문제 문장은 JSON에 옮기지 않고 답, 해설, PDF 안의 위치만 적습니다. UI형은 그 위치의 글자를 PDF에서 읽어 한 문제씩 보여 주고, 표와 코드는 그림으로 잘라 보여 줍니다. PDF형은 문제지를 통째로 보여 줍니다.

1. PDF를 `papers/`에 넣습니다. 출처의 이용 조건을 먼저 확인합니다.
2. `exams/`에 JSON을 만듭니다. `pdf`에 파일과 출처, 쪽 크기, 단, 정답표의 자리를 적습니다. 문제마다 정답(`answer`), 관련 레슨(`lesson`), 문제(`stem`)와 자료(`figure`)와 보기(`choices`)의 위치, 보기별 해설(`notes`)을 적습니다. `breaks`에는 문제와 보기 네 개의 줄이 바뀐 곳마다 단어 중간이면 `+`, 단어 사이면 빈칸을 적고, 그림뿐인 보기는 `null`로 둡니다. 위치는 `[쪽, 왼쪽, 위, 너비, 높이]`이고 단위는 PDF 포인트입니다.
3. `src/mock.rs`의 `SETS`에 한 줄을 추가하고 `cargo test`로 확인합니다.

모의고사는 레슨의 확인 문제(`quiz`)에서 뽑고 보기 순서를 섞습니다. 그래서 해설(`why`)에 보기 번호를 적으면 안 됩니다. 시험별 과목, 시간, 과목에 속하는 코스는 `exams/formats.json`, 화면 문구는 `exams/ui.json`에 있습니다. 답안은 브라우저에만 저장됩니다.

## 코드 구조

| 파일 | 맡은 일 |
|---|---|
| `src/model.rs` | 학습 내용의 형식 |
| `src/content.rs` | JSON 읽기, 언어 선택, 내용 검사 |
| `src/browser.rs` | 주소창과 브라우저 저장소 |
| `src/player.rs` | 장면 재생과 자동 반복, 일시 정지, 다시 보기 |
| `src/theme.rs` | 색 |
| `src/scene.rs`, `src/solid.rs` | 다이어그램의 배치와 움직임, 입체 도형과 소품 |
| `src/reading.rs`, `src/lesson.rs` | 레슨의 글 화면, 다이어그램 화면 |
| `src/header.rs`, `src/menu.rs`, `src/pages.rs` | 나머지 화면 |
| `src/mock.rs` | 기출문제와 모의고사의 형식, 출제, 채점 |
| `src/quiz.rs` | 회차 목록, 모의고사 방식 고르기, 랜덤 퀴즈 |
| `src/exam.rs`, `src/question.rs` | 시험 화면, 문제 카드 |
| `src/paper.rs` | 원본 문제지 보기(PDF형) |
| `src/pdf.rs`, `src/pdf.js` | PDF 그리기 |
| `src/icon.rs` | 아이콘 |
| `src/main.rs` | 전체 조립 |

글꼴은 Inter(SIL Open Font License, `fonts/OFL.txt`)이고 한글은 기기의 글꼴을 씁니다. 색과 공통 부품의 모양은 `input.css`에 모여 있습니다. PDF는 pdf.js(Apache License 2.0, `pdfjs/LICENSE`)로 그립니다. `papers/`의 문제지는 전자문제집 CBT(www.comcbt.com)의 자료이며 고치지 않은 원본입니다.
