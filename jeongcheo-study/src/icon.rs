//! 24칸 격자에 선으로 그린 아이콘

use leptos::prelude::*;

pub const BOOK: &str = "M12 6v14M12 6C10 4 6 4 3 5v14c3-1 7-1 9 1M12 6c2-2 6-2 9-1v14c-3-1-7-1-9 1";
pub const PENCIL: &str = "M4 20l1-5L16 4l4 4L9 19z M13 7l4 4";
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
pub const FLAG: &str = "M6 21V4 M6 5h12l-3 4 3 4H6";
pub const SHUFFLE: &str = "M3 7h3c5 0 6 10 11 10h4 M18 14l3 3-3 3 M3 17h3c2 0 3-1.5 4-3 M13 9c1-1.3 2-2 4-2h4 M18 4l3 3-3 3";
pub const LEFT: &str = "M15 6l-6 6 6 6";
pub const TARGET: &str = "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18z M12 7.5a4.5 4.5 0 1 0 0 9a4.5 4.5 0 0 0 0-9z M12 12h.01";
pub const BULB: &str = "M9 17c0-3-3-4-3-8a6 6 0 0 1 12 0c0 4-3 5-3 8z M10 21h4";

/// 소품과 과목에 쓰는 아이콘. 레슨 파일의 icon 값이 이름이다
pub fn block(name: &str) -> Option<&'static str> {
    Some(match name {
        "user" => "M12 4a4 4 0 1 0 0 8a4 4 0 0 0 0-8z M4 21c0-9 16-9 16 0",
        "server" => "M4 4h16v7H4z M4 13h16v7H4z M8 7.5h.01 M8 16.5h.01 M12 7.5h4 M12 16.5h4",
        "chip" => "M7 7h10v10H7z M10 3v4 M14 3v4 M10 17v4 M14 17v4 M3 10h4 M3 14h4 M17 10h4 M17 14h4",
        "memory" => "M3 7h18v10H3z M7 10v4 M12 10v4 M17 10v4 M7 17v3 M12 17v3 M17 17v3",
        "disk" => DISK,
        "file" => FILE,
        "folder" => FOLDER,
        "table" => "M4 5h16v14H4z M4 10h16 M4 14.5h16 M10 10v9",
        "lock" => "M6 11h12v9H6z M8.5 11V8a3.5 3.5 0 0 1 7 0v3",
        "key" => "M8 11a4 4 0 1 0 0 8a4 4 0 0 0 0-8z M11 12l8-8 M16 7l3 3",
        "globe" => GLOBE,
        "window" => "M3 5h18v14H3z M3 9.5h18 M6 7.3h.01 M9 7.3h.01",
        "code" => "M8 7l-5 5 5 5 M16 7l5 5-5 5 M14 4l-4 16",
        "gear" => "M12 8.5a3.5 3.5 0 1 0 0 7a3.5 3.5 0 0 0 0-7z M12 3v3 M12 18v3 M3 12h3 M18 12h3 M5.6 5.6l2.2 2.2 M16.2 16.2l2.2 2.2 M18.4 5.6l-2.2 2.2 M7.8 16.2l-2.2 2.2",
        "check" => CHECK,
        "bolt" => "M13 3L5 14h6l-1 7 8-11h-6z",
        "layers" => LAYERS,
        "list" => LIST,
        _ => return None,
    })
}

#[component]
pub fn Icon(#[prop(into)] d: Signal<&'static str>) -> impl IntoView {
    view! { <svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d=move || d.get() /></svg> }
}

/// 과목의 아이콘. 없는 이름이면 폴더를 쓴다
pub fn course(name: &str) -> &'static str {
    block(name).unwrap_or(FOLDER)
}

/// 사이트 로고: 입체 블록
#[component]
pub fn Logo() -> impl IntoView {
    view! {
        <svg viewBox="0 0 34 34" class="size-[34px] shrink-0 max-xl:size-7" aria-hidden="true" stroke="#b9602f" stroke-width="1.2" stroke-linejoin="round">
            <path d="M17 2.5L30 10V24L17 31.5L4 24V10Z" fill="#f0a068" />
            <path d="M17 17.5L30 10V24L17 31.5Z" fill="#e2874c" />
            <path d="M17 2.5L30 10L17 17.5L4 10Z" fill="#fbd0a6" />
        </svg>
    }
}
