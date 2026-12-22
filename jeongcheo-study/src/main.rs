mod browser;
mod content;
mod header;
mod icon;
mod lesson;
mod menu;
mod model;
mod pages;
mod player;
mod scene;
mod theme;

use leptos::{ev, prelude::*};
use content::Lang;
use header::Header;
use lesson::LessonPage;
use menu::Menu;
use pages::Board;

/// 레슨이 아닌 화면의 주소
const BOARDS: [&str; 3] = ["practice", "textbook", "cheatsheets"];

#[component]
fn App() -> impl IntoView {
    let lang = RwSignal::new(browser::read_lang());
    Effect::new(move |_| {
        let lang = lang.get();
        browser::write_lang(lang);
        if let Some(root) = document().document_element() { let _ = root.set_attribute("lang", lang.code()); }
        document().set_title(&content::load_ui(lang).site);
    });
    let dark = RwSignal::new(browser::read_dark());
    Effect::new(move |before: Option<bool>| {
        let dark = dark.get();
        // 직접 바꿨을 때만 저장해, 그 전에는 컴퓨터의 설정을 따른다
        if before.is_some() { browser::write_dark(dark); }
        if let Some(root) = document().document_element() { let _ = root.set_attribute("data-theme", if dark { "dark" } else { "light" }); }
        dark
    });
    // 언어를 바꾸면 그 언어의 내용으로 화면 전체를 다시 그린다
    view! { {move || view! { <Site lang=lang now=lang.get() dark=dark /> }} }
}

#[component]
fn Site(lang: RwSignal<Lang>, now: Lang, dark: RwSignal<bool>) -> impl IntoView {
    let lessons = StoredValue::new(content::load_lessons(now));
    let courses = StoredValue::new(content::load_courses(now));
    let ui = StoredValue::new(content::load_ui(now));
    let (hash, set_hash) = signal(browser::read_hash());
    let listener = window_event_listener(ev::hashchange, move |_| set_hash.set(browser::read_hash()));
    on_cleanup(move || listener.remove());

    let page = Memo::new(move |_| {
        let id = hash.get().0;
        if BOARDS.contains(&id.as_str()) { id } else { String::new() }
    });
    // 다른 화면에 다녀와도 보던 레슨과 단계로 돌아온다. 주소가 잘못됐으면 첫 레슨의 1단계
    let spot = Memo::new(move |old: Option<&(usize, usize)>| {
        let (id, step) = hash.get();
        let found = lessons.with_value(|all| {
            let i = all.iter().position(|l| l.id == id)?;
            Some((i, step.clamp(1, all[i].steps.len()) - 1))
        });
        match (found, old) {
            (Some(spot), _) => spot,
            (None, Some(old)) if BOARDS.contains(&id.as_str()) => *old,
            _ => (0, 0),
        }
    });
    let index = Memo::new(move |_| spot.get().0);
    let current = Memo::new(move |_| lessons.with_value(|all| all[index.get()].id.clone()));
    let learn_link = Memo::new(move |_| format!("#/{}/{}", current.get(), spot.get().1 + 1));

    let (done, set_done) = signal(browser::read_done());
    let finish = Callback::new(move |id: String| {
        set_done.update(|d| { d.insert(id); });
        done.with_untracked(browser::write_done);
    });
    // 다른 곳으로 이동하면 좁은 화면에서 연 메뉴를 닫는다
    let menu_open = RwSignal::new(false);
    Effect::new(move |_| { hash.track(); menu_open.set(false); });

    let lesson_page = move || {
        let i = index.get();
        let (lesson, next) = lessons.with_value(|all| {
            (all[i].clone(), all.get(i + 1).map(|l| (l.id.clone(), l.title.clone())))
        });
        let place = courses.with_value(|all| {
            all.iter().find_map(|course| {
                let n = course.lessons.iter().position(|e| e.id == lesson.id)?;
                Some((course.title.clone(), format!("{} {} / {}", ui.with_value(|u| u.lesson.clone()), n + 1, course.lessons.len())))
            })
        });
        // 레슨이 바뀌는 순간 옛 화면이 새 단계 번호를 읽지 않게 막는다
        let step = Memo::new(move |old: Option<&usize>| {
            let (at, step) = spot.get();
            if at == i { step } else { old.copied().unwrap_or(0) }
        });
        view! {
            <LessonPage lesson=lesson place=place.unwrap_or_default() next_lesson=next step=step finish=finish ui=ui.get_value() />
        }
    };

    view! {
        <div class="flex min-h-screen flex-col xl:h-screen">
            <Header lessons=lessons page=page learn_link=learn_link lang=lang dark=dark menu_open=menu_open ui=ui.get_value() />
            {move || {
                let id = page.get();
                if !id.is_empty() {
                    return view! {
                        <div class="xl:hidden"><Menu courses=courses lessons=lessons current=current done=done open=menu_open ui=ui.get_value() /></div>
                        <Board id=id courses=courses lessons=lessons ui=ui.get_value() />
                    }.into_any();
                }
                view! {
                    <div class="grid min-h-0 flex-1 gap-3 p-2.5 xl:grid-cols-[244px_minmax(0,1fr)_300px] xl:grid-rows-[minmax(0,1fr)] xl:pl-0 2xl:grid-cols-[262px_minmax(0,1fr)_320px]">
                        <Menu courses=courses lessons=lessons current=current done=done open=menu_open ui=ui.get_value() />
                        {lesson_page}
                    </div>
                }.into_any()
            }}
        </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
