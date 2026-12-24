mod browser;
mod content;
mod exam;
mod header;
mod icon;
mod lesson;
mod menu;
mod mock;
mod model;
mod pages;
mod paper;
mod pdf;
mod player;
mod question;
mod quiz;
mod reading;
mod scene;
mod solid;
mod theme;

use leptos::{ev, prelude::*};
use content::Lang;
use header::{Header, Tabs};
use lesson::{LessonPage, Place};
use menu::Menu;
use pages::Board;
use quiz::{MockPage, PastPage};
use reading::ReadingPage;

/// 레슨이 아닌 화면의 주소
const PAST: &str = "past";
const MOCK: &str = "mock";
/// 주소 뒷부분이 있으면 문제를 푸는 화면
const SOLVING: [&str; 2] = [PAST, MOCK];
const BOARDS: [&str; 4] = [PAST, MOCK, "practice", "cheatsheets"];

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
    // 직접 고르기 전에는 보는 중에 바뀌어도 컴퓨터나 휴대폰의 설정을 따른다
    browser::on_system_theme(move || dark.set(browser::read_dark()));
    Effect::new(move |_| {
        let dark = dark.get();
        if let Some(root) = document().document_element() { let _ = root.set_attribute("data-theme", if dark { "dark" } else { "light" }); }
    });
    let exam = RwSignal::new(exam_for_address());
    Effect::new(move |_| browser::write_exam(&exam.get()));
    // 언어나 시험을 바꾸면 그 내용으로 화면 전체를 다시 그린다
    view! { {move || view! { <Site lang=lang now=lang.get() dark=dark exam=exam exam_now=exam.get() /> }} }
}

/// 주소에 맞는 시험. 받은 주소의 레슨이 고른 시험에 없으면 그 레슨이 있는 시험을 연다
fn exam_for_address() -> String {
    let exams = content::load_exams(Lang::En);
    let (saved, lesson) = (browser::read_exam(), browser::read_hash().0);
    let saved = exams.iter().find(|e| e.id == saved).unwrap_or(&exams[0]);
    let exam = if saved.has(&lesson) { saved } else { exams.iter().find(|e| e.has(&lesson)).unwrap_or(saved) };
    exam.id.clone()
}

#[component]
fn Site(lang: RwSignal<Lang>, now: Lang, dark: RwSignal<bool>, exam: RwSignal<String>, exam_now: String) -> impl IntoView {
    let exams = StoredValue::new(content::load_exams(now));
    let picked = exams.with_value(|all| all.iter().find(|e| e.id == exam_now).unwrap_or(&all[0]).clone());
    let lessons = StoredValue::new(content::lessons_of(&picked, now));
    let courses = StoredValue::new(picked.courses);
    let diagram = RwSignal::new(browser::read_diagram());
    Effect::new(move |_| browser::write_diagram(diagram.get()));
    let ui = StoredValue::new(content::load_ui(now));
    let (hash, set_hash) = signal(browser::read_hash());
    // hash 신호는 주소의 앞부분만 담으므로, 뒷부분은 주소가 바뀔 때마다 따로 읽는다
    let raw_part = RwSignal::new(browser::read_part());
    let listener = window_event_listener(ev::hashchange, move |_| {
        set_hash.set(browser::read_hash());
        raw_part.set(browser::read_part());
        let id = exam_for_address();
        if id != exam.get_untracked() { exam.set(id); }
    });
    on_cleanup(move || listener.remove());

    let page = Memo::new(move |_| {
        let id = hash.get().0;
        if BOARDS.contains(&id.as_str()) { id } else { String::new() }
    });
    let part = Memo::new(move |_| raw_part.get());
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
            all.iter().enumerate().find_map(|(i, course)| {
                let n = course.lessons.iter().position(|e| e.id == lesson.id)?;
                let at = ui.with_value(|u| u.lesson_at.replace("{a}", &(n + 1).to_string()).replace("{b}", &course.lessons.len().to_string()));
                Some(Place { course: format!("{:02}. {}", i + 1, course.title), icon: icon::course(&course.icon), at })
            })
        });
        // 레슨이 바뀌는 순간 옛 화면이 새 단계 번호를 읽지 않게 막는다
        let step = Memo::new(move |old: Option<&usize>| {
            let (at, step) = spot.get();
            if at == i { step } else { old.copied().unwrap_or(0) }
        });
        let place = place.unwrap_or_default();
        if diagram.get() {
            view! { <LessonPage lesson=lesson place=place next_lesson=next step=step finish=finish ui=ui.get_value() /> }.into_any()
        } else {
            view! { <ReadingPage lesson=lesson place=place next_lesson=next step=step finish=finish diagram=diagram ui=ui.get_value() /> }.into_any()
        }
    };

    view! {
        <div class="flex min-h-screen flex-col xl:h-screen">
            <Header exams=exams exam=exam current=current diagram=diagram lessons=lessons page=page learn_link=learn_link lang=lang dark=dark menu_open=menu_open ui=ui.get_value() />
            // 문제를 푸는 동안에는 자리를 차지하지 않게 숨긴다
            {move || part.with(|p| p.is_empty() || !SOLVING.contains(&page.get().as_str())).then(|| view! { <Tabs page=page learn_link=learn_link ui=ui.get_value() /> })}
            {move || {
                let id = page.get();
                if !id.is_empty() {
                    return view! {
                        <div class="xl:hidden"><Menu exams=exams exam=exam courses=courses lessons=lessons current=current done=done open=menu_open diagram=diagram ui=ui.get_value() /></div>
                        {match id.as_str() {
                            PAST => view! { <PastPage part=part exam=exam.get_untracked() lang=now page=ui.with_value(|u| u.past.clone()) courses=courses lessons=lessons /> }.into_any(),
                            MOCK => view! { <MockPage part=part exam=exam.get_untracked() lang=now page=ui.with_value(|u| u.mock.clone()) courses=courses lessons=lessons /> }.into_any(),
                            _ => view! { <Board id=id courses=courses lessons=lessons ui=ui.get_value() /> }.into_any(),
                        }}
                    }.into_any();
                }
                view! {
                    <div class="grid min-h-0 flex-1 xl:grid-cols-[264px_minmax(0,1fr)] 2xl:grid-cols-[276px_minmax(0,1fr)]">
                        <Menu exams=exams exam=exam courses=courses lessons=lessons current=current done=done open=menu_open diagram=diagram ui=ui.get_value() />
                        <div class="grid min-h-0 min-w-0 content-start gap-4 p-4 max-xl:pb-20 xl:grid-cols-[minmax(0,1fr)_320px] xl:grid-rows-[minmax(0,1fr)_auto] xl:content-stretch xl:pt-6 xl:pr-[21px] 2xl:grid-cols-[minmax(0,1fr)_345px]">{lesson_page}</div>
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
