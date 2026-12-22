mod browser;
mod content;
mod lesson;
mod menu;
mod model;
mod player;
mod scene;
mod theme;

use leptos::{ev, prelude::*};
use content::Lang;
use lesson::LessonPage;
use menu::Menu;

#[component]
fn App() -> impl IntoView {
    let lang = RwSignal::new(browser::read_lang());
    Effect::new(move |_| {
        let lang = lang.get();
        browser::write_lang(lang);
        if let Some(root) = document().document_element() { let _ = root.set_attribute("lang", lang.code()); }
        document().set_title(&content::load_ui(lang).site);
    });
    // 언어를 바꾸면 그 언어의 내용으로 화면 전체를 다시 그린다
    view! { {move || view! { <Site lang=lang now=lang.get() /> }} }
}

#[component]
fn Site(lang: RwSignal<Lang>, now: Lang) -> impl IntoView {
    let lessons = StoredValue::new(content::load_lessons(now));
    let courses = StoredValue::new(content::load_courses(now));
    let ui = StoredValue::new(content::load_ui(now));
    let (hash, set_hash) = signal(browser::read_hash());
    let listener = window_event_listener(ev::hashchange, move |_| set_hash.set(browser::read_hash()));
    on_cleanup(move || listener.remove());

    // 주소에 레슨이 없거나 잘못됐으면 첫 레슨을 보여 준다
    let index = Memo::new(move |_| {
        let id = hash.get().0;
        lessons.with_value(|all| all.iter().position(|l| l.id == id).unwrap_or(0))
    });
    let current = Memo::new(move |_| lessons.with_value(|all| all[index.get()].id.clone()));

    let (done, set_done) = signal(browser::read_done());
    let finish = Callback::new(move |id: String| {
        set_done.update(|d| { d.insert(id); });
        done.with_untracked(browser::write_done);
    });

    view! {
        <div class="grid min-h-screen lg:grid-cols-[250px_1fr]">
            <Menu courses=courses lessons=lessons current=current done=done ui=ui.get_value() lang=lang />
            <main class="min-w-0 p-4">
                {move || {
                    let i = index.get();
                    let (lesson, next) = lessons.with_value(|all| {
                        (all[i].clone(), all.get(i + 1).map(|l| (l.id.clone(), l.title.clone())))
                    });
                    let place = courses.with_value(|all| {
                        all.iter().enumerate().find_map(|(c, course)| {
                            let n = course.lessons.iter().position(|e| e.id == lesson.id)?;
                            Some(format!("{:02}. {} / {} {}", c + 1, course.title, ui.with_value(|u| u.lesson.clone()), n + 1))
                        })
                    });
                    let last = lesson.steps.len();
                    // 잘못된 주소로 첫 레슨이 열렸을 때는 1단계부터 시작한다
                    let id = lesson.id.clone();
                    let step = Memo::new(move |_| {
                        let (wanted, step) = hash.get();
                        if wanted == id { step.clamp(1, last) - 1 } else { 0 }
                    });
                    view! {
                        <LessonPage lesson=lesson place=place.unwrap_or_default() next_lesson=next step=step finish=finish ui=ui.get_value() />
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
