# 개발 서버용 이미지. 배포는 GitHub Actions가 맡는다
FROM rust:1.97
ARG TRUNK_VERSION=v0.22.3
RUN rustup target add wasm32-unknown-unknown
RUN set -eu; \
    case "$(uname -m)" in \
      x86_64) sum=755255661b7742c87dcf7f966d71c5b0b36cc45ab937305f3a5d297c46f5e797 ;; \
      aarch64) sum=daa2bc863f4efd682f0b7497f7e2f798072e36d76a127993b5a8c37eba6fb67f ;; \
    esac; \
    curl -sSfL -o /tmp/trunk.tgz "https://github.com/trunk-rs/trunk/releases/download/${TRUNK_VERSION}/trunk-$(uname -m)-unknown-linux-gnu.tar.gz"; \
    echo "$sum  /tmp/trunk.tgz" | sha256sum -c -; \
    tar xzf /tmp/trunk.tgz -C /usr/local/bin; \
    rm /tmp/trunk.tgz
WORKDIR /app
CMD ["trunk", "serve", "--poll", "--poll-interval", "1s", "--dist", "/tmp/dist"]
