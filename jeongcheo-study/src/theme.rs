//! 내용의 종류를 화면의 색으로 바꾸는 곳. 색 값은 input.css 에 밝을 때와 어두울 때를 따로 둔다

use crate::model::{Color, Kind};

/// 입체 도형의 물감 이름. 뒤에 -top, -left, -right 를 붙이면 면의 색이 된다
pub fn paint(color: Color) -> &'static str {
    match color {
        Color::Blue => "blue",
        Color::Orange => "orange",
        Color::Green => "green",
        Color::Purple => "purple",
        Color::Red => "red",
        Color::Gray => "gray",
    }
}

/// 토큰과 막대
pub fn hex(color: Color) -> &'static str {
    match color {
        Color::Blue => "#bcd3e4",
        Color::Orange => "#f6d58e",
        Color::Green => "#bcd8b4",
        Color::Purple => "#cfc7ec",
        Color::Red => "#ee9b79",
        Color::Gray => "#e6ded7",
    }
}

/// 연결선과 그 뜻을 알려 주는 표시
pub fn pipe(color: Color) -> &'static str {
    match color {
        Color::Blue => "var(--pipe-blue)",
        Color::Orange => "var(--pipe-orange)",
        Color::Green => "var(--pipe-green)",
        Color::Purple => "var(--pipe-purple)",
        Color::Red => "var(--pipe-red)",
        Color::Gray => "var(--pipe-gray)",
    }
}

/// 단계 종류 이름표의 글자색과 바탕색
pub fn badge(kind: Kind) -> &'static str {
    match kind {
        Kind::Problem => "color:var(--problem-ink);background:var(--problem-bg)",
        Kind::Idea => "color:var(--idea-ink);background:var(--idea-bg)",
        Kind::Solution => "color:var(--solution-ink);background:var(--solution-bg)",
        Kind::Recap => "color:var(--recap-ink);background:var(--recap-bg)",
    }
}
