//! 내용의 종류를 화면의 색으로 바꾸는 곳

use crate::model::{Color, Kind};

/// 블록과 토큰
pub fn hex(color: Color) -> &'static str {
    match color {
        Color::Blue => "#b4c9ec",
        Color::Orange => "#f3cf8e",
        Color::Green => "#b3d798",
        Color::Purple => "#d2c6ec",
        Color::Red => "#eda79b",
        Color::Gray => "#ddd5c8",
    }
}

/// 블록 면에 쓰는 물감의 이름. 색은 input.css 에 밝을 때와 어두울 때를 따로 둔다
pub const PAINTS: [&str; 6] = ["blue", "orange", "green", "purple", "red", "gray"];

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

/// 왼쪽 메뉴의 폴더. 작아서 더 진한 색을 쓴다
pub fn folder(color: Color) -> &'static str {
    match color {
        Color::Blue => "#4a80c4",
        Color::Orange => "#d9824f",
        Color::Green => "#57a05c",
        Color::Purple => "#7a62c9",
        Color::Red => "#c9566e",
        Color::Gray => "#66707f",
    }
}

pub fn badge(kind: Kind) -> &'static str {
    match kind {
        Kind::Problem => "bg-problem",
        Kind::Idea => "bg-idea",
        Kind::Solution => "bg-solution",
        Kind::Recap => "bg-recap",
    }
}
