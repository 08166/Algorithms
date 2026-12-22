//! 주소창과 브라우저 저장소를 다루는 곳

use crate::content::Lang;
use leptos::{prelude::*, web_sys::Storage};
use std::collections::HashSet;

const DONE_KEY: &str = "done-lessons";
const LANG_KEY: &str = "lang";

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

/// step은 0부터, 주소에는 1부터 적는다
pub fn open_step(id: &str, step: usize) {
    let _ = window().location().set_hash(&format!("/{id}/{}", step + 1));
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
