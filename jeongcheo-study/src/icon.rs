//! 24칸 격자에 선으로 그린 아이콘

use leptos::prelude::*;

pub const BOOK: &str = "M12 6v14M12 6C10 4 6 4 3 5v14c3-1 7-1 9 1M12 6c2-2 6-2 9-1v14c-3-1-7-1-9 1";
pub const PENCIL: &str = "M4 20l1-5L16 4l4 4L9 19z M13 7l4 4";
pub const MAP: &str = "M3 6l6-2 6 2 6-2v14l-6 2-6-2-6 2z M9 4v14 M15 6v14";
pub const GRID: &str = "M4 4h6v6H4z M14 4h6v6h-6z M4 14h6v6H4z M14 14h6v6h-6z";
pub const SEARCH: &str = "M11 4a7 7 0 1 0 0 14a7 7 0 0 0 0-14z M16.5 16.5L21 21";
pub const GLOBE: &str = "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18z M3 12h18 M12 3c-5 5-5 13 0 18c5-5 5-13 0-18z";
pub const MOON: &str = "M20 14A8.5 8.5 0 1 1 10 4a7 7 0 0 0 10 10z";
pub const SUN: &str = "M12 8a4 4 0 1 0 0 8a4 4 0 0 0 0-8z M12 2v2 M12 20v2 M2 12h2 M20 12h2 M5 5l1.4 1.4 M17.6 17.6L19 19 M19 5l-1.4 1.4 M6.4 17.6L5 19";
pub const MENU: &str = "M4 6h16 M4 12h16 M4 18h16";
pub const DOWN: &str = "M6 9l6 6 6-6";
pub const RIGHT: &str = "M9 6l6 6-6 6";
pub const FOLDER: &str = "M3 6a1 1 0 0 1 1-1h5l2 3h9a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1z";
pub const FILE: &str = "M6 3h8l5 5v13H6z M14 3v5h5";
pub const CHECK: &str = "M5 12.5l4.5 4.5L19 7.5";
pub const CLOCK: &str = "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18z M12 7v5l3 2";
pub const LIST: &str = "M9 6h12 M9 12h12 M9 18h12 M4 6h.01 M4 12h.01 M4 18h.01";
pub const LAYERS: &str = "M12 3l9 5-9 5-9-5z M3 12.5l9 5 9-5 M3 17l9 5 9-5";
pub const DISK: &str = "M4 6c0-4 16-4 16 0v12c0 4-16 4-16 0z M4 6c0 4 16 4 16 0 M4 12c0 4 16 4 16 0";
pub const REPLAY: &str = "M4 4v6h6 M4.5 10A8 8 0 1 1 4 14";
pub const PAUSE: &str = "M6 4h4v16H6z M14 4h4v16h-4z";
pub const PLAY: &str = "M7 4l12 8-12 8z";
pub const LEFT_ARROW: &str = "M20 12H4 M10 6l-6 6 6 6";
pub const RIGHT_ARROW: &str = "M4 12h16 M14 6l6 6-6 6";
pub const BULB: &str = "M9 17c0-3-3-4-3-8a6 6 0 0 1 12 0c0 4-3 5-3 8z M10 21h4";

#[component]
pub fn Icon(#[prop(into)] d: Signal<&'static str>) -> impl IntoView {
    view! { <svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d=move || d.get() /></svg> }
}

/// 사이트 로고: 입체 블록 세 개
#[component]
pub fn Logo() -> impl IntoView {
    let block = |x: f64, y: f64, color: &'static str| view! {
        <g transform=format!("translate({x} {y})") stroke="#1d1b18" stroke-width="1.4" stroke-linejoin="round">
            <path d="M0 4l7-4 7 4v7l-7 4-7-4z" fill=color />
            <path d="M0 4l7 4 7-4M7 8v7" fill="none" />
        </g>
    };
    view! {
        <svg viewBox="0 0 32 32" class="size-[26px] shrink-0" aria-hidden="true">
            {block(9.0, 1.0, "#f3b47f")}{block(1.0, 15.0, "#b9cdf0")}{block(17.0, 15.0, "#cfe3b2")}
        </svg>
    }
}
