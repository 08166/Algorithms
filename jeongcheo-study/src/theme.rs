//! 내용의 종류를 화면의 색으로 바꾸는 곳

use crate::model::{Color, Kind};

pub fn hex(color: Color) -> &'static str {
    match color {
        Color::Blue => "#b9cdf0",
        Color::Orange => "#f2c48d",
        Color::Green => "#b5d79a",
        Color::Purple => "#d3c5ee",
        Color::Red => "#eda79b",
        Color::Gray => "#ddd5c8",
    }
}

pub fn badge(kind: Kind) -> &'static str {
    match kind {
        Kind::Problem => "bg-red-200",
        Kind::Idea => "bg-violet-200",
        Kind::Solution => "bg-lime-200",
        Kind::Recap => "bg-amber-200",
    }
}
