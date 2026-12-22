# 그림으로 이해하는 정보처리

정보처리산업기사 내용을 움직이는 그림으로 배우는 정적 사이트입니다. Rust(Leptos)를 WASM으로 빌드합니다.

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
3. `src/model.rs`의 `FILES`에 한 줄을 추가합니다.
4. `cargo test`로 오타를 확인합니다.

레슨은 단계(`steps`)로, 단계는 차례로 재생되는 장면(`frames`)으로 이루어집니다. 장면에는 토큰의 위치(`at`)와 말풍선(`notes`)을 적습니다.
