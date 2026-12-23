//! 문제지 PDF를 그리는 pdf.js와 이어 주는 곳

use leptos::{prelude::*, web_sys::{js_sys::Function, HtmlElement}};
use send_wrapper::SendWrapper;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/src/pdf.js")]
extern "C" {
    fn show(host: &HtmlElement, url: &str, done: &Closure<dyn FnMut(bool)>) -> Function;
}

/// host 안의 canvas에 문제지를 그린다. 화면이 사라지면 그리기를 멈춘다.
/// ready 는 처음에 None, 그린 뒤에는 성공했는지를 담는다
pub fn draw(host: &HtmlElement, url: &str, ready: RwSignal<Option<bool>>) {
    let done = Closure::new(move |ok| { ready.try_set(Some(ok)); });
    let stop = show(host, url, &done);
    let kept = SendWrapper::new((stop, done));
    on_cleanup(move || { let _ = kept.0.call0(&JsValue::NULL); });
}
