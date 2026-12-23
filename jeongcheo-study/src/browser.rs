//! 주소창과 브라우저 저장소를 다루는 곳

use crate::{content::Lang, mock::{Format, Run}};
use leptos::{prelude::*, web_sys::Storage};
use std::collections::HashSet;

const DONE_KEY: &str = "done-lessons";
const LANG_KEY: &str = "lang";
const THEME_KEY: &str = "theme";
const EXAM_KEY: &str = "exam";
const VIEW_KEY: &str = "view";
const LAYOUT_KEY: &str = "layout";
const PAPER_KEY: &str = "paper";

/// 주소 끝의 `#/레슨id/단계` 를 읽는다. 단계가 없거나 숫자가 아니면 1
fn parse_hash(hash: &str) -> (String, usize) {
    let mut parts = hash.trim_start_matches("#/").split('/');
    let id = parts.next().unwrap_or_default().to_string();
    let step = parts.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    (id, step)
}

pub fn read_hash() -> (String, usize) {
    parse_hash(&window().location().hash().unwrap_or_default())
}

/// 주소 `#/past/회차id` 나 `#/mock/방식` 의 뒷부분. 없으면 빈 문자열
pub fn read_part() -> String {
    window().location().hash().unwrap_or_default().split('/').nth(2).unwrap_or_default().to_string()
}

/// step은 0부터, 주소에는 1부터 적는다
pub fn open_step(id: &str, step: usize) {
    let _ = window().location().set_hash(&format!("/{id}/{}", step + 1));
}

/// 주소를 비워 첫 레슨으로 돌아간다
pub fn open_home() {
    let _ = window().location().set_hash("/");
}

/// 저장소를 막아 둔 브라우저에서는 None. 그때도 학습은 할 수 있어야 하므로 저장만 건너뛴다
fn storage() -> Option<Storage> {
    window().local_storage().ok().flatten()
}

fn read(key: &str) -> String {
    storage().and_then(|s| s.get_item(key).ok().flatten()).unwrap_or_default()
}

fn write(key: &str, value: &str) {
    if let Some(s) = storage() {
        let _ = s.set_item(key, value);
    }
}

pub fn read_done() -> HashSet<String> {
    read(DONE_KEY).split(',').filter(|s| !s.is_empty()).map(String::from).collect()
}

pub fn write_done(done: &HashSet<String>) {
    write(DONE_KEY, &done.iter().cloned().collect::<Vec<_>>().join(","));
}

/// 저장해 둔 언어가 없으면 영어로 시작한다
pub fn read_lang() -> Lang {
    if read(LANG_KEY) == Lang::Ko.code() { Lang::Ko } else { Lang::En }
}

pub fn write_lang(lang: Lang) {
    write(LANG_KEY, lang.code());
}

/// 고른 적이 없으면 컴퓨터의 설정을 따른다
pub fn read_dark() -> bool {
    match read(THEME_KEY).as_str() {
        "dark" => true,
        "light" => false,
        _ => window().match_media("(prefers-color-scheme: dark)").ok().flatten().is_some_and(|m| m.matches()),
    }
}

/// 휴대폰처럼 좁은 화면인지
pub fn is_narrow() -> bool {
    window().match_media("(max-width: 639px)").ok().flatten().is_some_and(|m| m.matches())
}

/// 운영체제에서 동작 줄이기를 켰는지
pub fn prefers_less_motion() -> bool {
    window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches())
}

pub fn write_dark(dark: bool) {
    write(THEME_KEY, if dark { "dark" } else { "light" });
}

/// 고른 시험의 id. 고른 적이 없으면 빈 문자열
pub fn read_exam() -> String {
    read(EXAM_KEY)
}

pub fn write_exam(id: &str) {
    write(EXAM_KEY, id);
}

/// 고른 적이 없으면 글로 읽는 화면으로 시작한다
pub fn read_diagram() -> bool {
    read(VIEW_KEY) == "diagram"
}

pub fn write_diagram(diagram: bool) {
    write(VIEW_KEY, if diagram { "diagram" } else { "text" });
}

/// 저장해 둔 답안. 시험의 형식과 맞지 않으면 없는 것으로 본다
pub fn read_run(id: &str, format: &Format) -> Option<Run> {
    serde_json::from_str(&read(&format!("mock-{id}"))).ok().filter(|r: &Run| r.fits(format))
}

pub fn write_run(id: &str, run: &Run) {
    if let Ok(text) = serde_json::to_string(run) { write(&format!("mock-{id}"), &text); }
}

pub fn clear_run(id: &str) {
    write(&format!("mock-{id}"), "");
}

/// 기출문제를 원본 문제지로 볼지. 고른 적이 없으면 한 문제씩 본다
pub fn read_paper() -> bool {
    read(LAYOUT_KEY) == "pdf"
}

pub fn write_paper(paper: bool) {
    write(LAYOUT_KEY, if paper { "pdf" } else { "ui" });
}

/// 문제지를 크게 볼지. 고른 적이 없으면 좁은 화면에서만 크게 본다
pub fn read_large() -> bool {
    match read(PAPER_KEY).as_str() {
        "large" => true,
        "page" => false,
        _ => window().match_media("(max-width: 1023px)").ok().flatten().is_some_and(|m| m.matches()),
    }
}

pub fn write_large(large: bool) {
    write(PAPER_KEY, if large { "large" } else { "page" });
}

/// 글자를 입력하는 중이거나 키보드로 버튼에 초점을 둔 상태인지. 이때는 단축키가 끼어들지 않는다
pub fn is_typing(space: bool) -> bool {
    document().active_element().is_some_and(|e| {
        e.tag_name() == "INPUT" || (space && e.matches(":focus-visible").unwrap_or(false))
    })
}

#[cfg(test)]
mod tests {
    use super::parse_hash;

    #[test]
    fn broken_address_falls_back_to_first_step() {
        for hash in ["", "#", "#/", "#/x", "#/x/", "#/x/-1", "#/x/abc", "#/x/99999999999999999999999"] {
            assert_eq!(parse_hash(hash).1, 1, "{hash}");
        }
    }
}
