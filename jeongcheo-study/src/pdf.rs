//! 문제가 있는 PDF를 그리는 pdf.js와 이어 주는 곳

use leptos::{prelude::*, web_sys::{js_sys::Function, HtmlElement}};
use send_wrapper::SendWrapper;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/src/pdf.js")]
extern "C" {
    fn warm(url: &str);
    fn show(host: &HtmlElement, url: &str, lazy: bool, done: &Closure<dyn FnMut(bool)>) -> Function;
}

/// 문제를 열기 전에 PDF를 미리 받아 둔다
pub fn prepare(url: &str) {
    warm(url);
}

/// host 안에 문제의 글자와 그림을 채운다. 화면이 사라지면 그리기를 멈춘다.
/// lazy 이면 밀어서 보는 긴 화면이라 가까운 것만 그린다.
/// ready 는 처음에 None, 그린 뒤에는 성공했는지를 담는다
pub fn draw(host: &HtmlElement, url: &str, lazy: bool, ready: RwSignal<Option<bool>>) {
    let done = Closure::new(move |ok| { ready.try_set(Some(ok)); });
    let stop = show(host, url, lazy, &done);
    let kept = SendWrapper::new((stop, done));
    on_cleanup(move || { let _ = kept.0.call0(&JsValue::NULL); });
}
