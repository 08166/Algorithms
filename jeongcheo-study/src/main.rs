mod lesson;
mod menu;
mod model;
mod scene;

use leptos::{ev, prelude::*};
use lesson::LessonPage;
use menu::Menu;
use std::collections::HashSet;

const DONE_KEY: &str = "done-lessons";

/// 주소 끝의 `#/레슨id/단계` 를 읽는다. 예: #/cpu-scheduling/3
fn read_hash() -> (String, usize) {
    let hash = window().location().hash().unwrap_or_default();
    let mut parts = hash.trim_start_matches("#/").split('/');
    let id = parts.next().unwrap_or_default().to_string();
    let step = parts.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    (id, step)
}

/// 끝까지 본 레슨을 브라우저에 저장해 진행도를 유지한다
fn storage() -> Option<leptos::web_sys::Storage> {
    window().local_storage().ok().flatten()
}

fn read_done() -> HashSet<String> {
    let saved = storage().and_then(|s| s.get_item(DONE_KEY).ok().flatten());
    saved.unwrap_or_default().split(',').filter(|s| !s.is_empty()).map(String::from).collect()
}

#[component]
fn App() -> impl IntoView {
    let lessons = StoredValue::new(model::load_lessons());
    let courses = StoredValue::new(model::load_courses());
    let (hash, set_hash) = signal(read_hash());
    let listener = window_event_listener(ev::hashchange, move |_| set_hash.set(read_hash()));
    on_cleanup(move || listener.remove());

    // 주소에 레슨이 없거나 잘못됐으면 첫 레슨을 보여 준다
    let index = Memo::new(move |_| {
        let id = hash.get().0;
        lessons.with_value(|all| all.iter().position(|l| l.id == id).unwrap_or(0))
    });
    let current = Memo::new(move |_| lessons.with_value(|all| all[index.get()].id.clone()));

    let (done, set_done) = signal(read_done());
    let finish = Callback::new(move |id: String| {
        set_done.update(|d| { d.insert(id); });
        let list = done.get_untracked().into_iter().collect::<Vec<_>>().join(",");
        if let Some(s) = storage() { let _ = s.set_item(DONE_KEY, &list); }
    });

    view! {
        <div class="grid min-h-screen lg:grid-cols-[250px_1fr]">
            <Menu courses=courses lessons=lessons current=current done=done />
            <main class="min-w-0 p-4">
                {move || {
                    let i = index.get();
                    let (lesson, next) = lessons.with_value(|all| {
                        (all[i].clone(), all.get(i + 1).map(|l| (l.id.clone(), l.title.clone())))
                    });
                    let place = courses.with_value(|all| {
                        all.iter().enumerate().find_map(|(c, course)| {
                            let n = course.lessons.iter().position(|e| e.id == lesson.id)?;
                            Some(format!("{:02}. {} / 레슨 {}", c + 1, course.title, n + 1))
                        })
                    });
                    let last = lesson.steps.len();
                    let step = Memo::new(move |_| hash.get().1.clamp(1, last) - 1);
                    view! {
                        <LessonPage lesson=lesson place=place.unwrap_or_default() next_lesson=next step=step finish=finish />
                    }
                }}
            </main>
        </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
