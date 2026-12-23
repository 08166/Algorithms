use crate::{content::Lang, header::{Exams, Languages, Views}, icon::*, model::{Course, Exam, Lesson, Ui}, theme};
use leptos::prelude::*;
use std::collections::HashSet;

/// 왼쪽 코스 메뉴: 과목 폴더 안에 레슨이 들어 있다
#[component]
pub fn Menu(
    exams: StoredValue<Vec<Exam>>,
    exam: RwSignal<String>,
    courses: StoredValue<Vec<Course>>,
    lessons: StoredValue<Vec<Lesson>>,
    current: Memo<String>,
    done: ReadSignal<HashSet<String>>,
    open: RwSignal<bool>,
    lang: RwSignal<Lang>,
    diagram: RwSignal<bool>,
    ui: Ui,
) -> impl IntoView {
    let ready = lessons.with_value(|l| l.len());
    // 저장된 값에 지금은 없는 레슨이 남아 있어도 세지 않는다
    let finished = move || lessons.with_value(|all| done.with(|d| all.iter().filter(|l| d.contains(&l.id)).count()));

    let folders = courses.get_value().into_iter().enumerate().map(|(i, c)| {
        let ids: Vec<String> = c.lessons.iter().map(|e| e.id.clone()).collect();
        let total = ids.len();
        let inside = ids.clone();
        let is_here = Memo::new(move |_| inside.contains(&current.get()));
        let count = move || done.with(|d| ids.iter().filter(|id| d.contains(*id)).count());
        view! {
            <details class="group" prop:open=move || is_here.get()>
                <summary class="flex min-h-[29px] list-none items-center gap-2 py-1 text-[13.5px] leading-tight font-semibold [&::-webkit-details-marker]:hidden">
                    <span class="transition-transform group-open:rotate-90"><Icon d=RIGHT /></span>
                    <svg viewBox="0 0 24 24" class="size-[19px] shrink-0" stroke="#1d1b18" stroke-opacity="0.35" fill=theme::folder(c.color) aria-hidden="true"><path d=FOLDER /></svg>
                    <span class="min-w-0">{format!("{:02}. {}", i + 1, c.title)}</span>
                    <span class="ml-auto shrink-0 text-[11px] whitespace-nowrap text-mute">{move || format!("{}/{total}", count())}</span>
                </summary>
                <ul class="mb-2 ml-[17px]">
                    {c.lessons.into_iter().map(|e| entry(lessons, current, done, e.id, e.title, &ui.soon)).collect_view()}
                </ul>
            </details>
        }
    }).collect_view();

    let pages = [("mock", CLOCK, ui.mock.name.clone()), ("practice", PENCIL, ui.practice.name.clone()), ("cheatsheets", GRID, ui.cheatsheets.name.clone())];

    view! {
        <aside
            class="z-20 flex-col px-3 pt-5 pb-3 max-xl:fixed max-xl:inset-y-0 max-xl:left-0 max-xl:w-72 max-xl:border-r max-xl:border-line max-xl:bg-paper max-xl:pt-16 xl:flex xl:min-h-0"
            class=("hidden", move || !open.get())
            class=("flex", move || open.get())
        >
            <div class="mb-4 flex flex-wrap gap-2 md:hidden">
                <Exams exams=exams exam=exam current=current label=ui.exam.clone() />
                <div class="flex gap-2 sm:hidden"><Views diagram=diagram ui=ui.clone() /><Languages lang=lang label=ui.language.clone() /></div>
            </div>
            <p class="flex items-center gap-2 px-2.5 pb-3 text-[15px] font-bold">
                <svg viewBox="0 0 24 24" class="size-5 fill-ink" aria-hidden="true"><path d=FOLDER /></svg>
                {ui.course.clone()}
                <span class="ml-auto text-[11px] font-semibold text-mute">{ui.count.replace("{n}", &ready.to_string())}</span>
            </p>
            <nav class="mb-3 grid grid-cols-3 gap-1 xl:hidden">
                {pages.map(|(id, icon, name)| view! {
                    <a class="btn justify-center px-1! py-1.5 text-[11.5px]" href=format!("#/{id}")><Icon d=icon />{name}</a>
                }).into_iter().collect_view()}
            </nav>
            <nav class="min-h-0 flex-1 overflow-y-auto px-2.5 [scrollbar-width:thin]" aria-label=ui.course>{folders}</nav>
            <p class="panel mt-3 flex justify-between p-3">
                <b class="cap">{ui.progress}</b>
                <b>{move || format!("{} / {ready}", finished())}</b>
            </p>
        </aside>
    }
}

/// 레슨 한 줄. 왼쪽에 나뭇가지 선이 이어진다
fn entry(
    lessons: StoredValue<Vec<Lesson>>,
    current: Memo<String>,
    done: ReadSignal<HashSet<String>>,
    id: String,
    title: String,
    soon: &str,
) -> AnyView {
    const BRANCH: &str = "relative border-l border-line py-0.5 pl-3.5 last:border-transparent before:absolute before:top-0 before:-left-px before:h-[13px] before:w-2.5 before:border-b before:border-l before:border-line";
    if !lessons.with_value(|all| all.iter().any(|l| l.id == id)) {
        return view! { <li class=BRANCH><span class="flex gap-2.5 px-2 py-0.5 text-mute"><Icon d=FILE />{format!("{title} ({soon})")}</span></li> }.into_any();
    }
    let (a, b, href) = (id.clone(), id.clone(), format!("#/{id}/1"));
    let here = Memo::new(move |_| current.get() == a);
    let is_done = Memo::new(move |_| done.with(|d| d.contains(&b)));
    view! {
        <li class=BRANCH>
            <a
                href=href
                class="flex gap-2 rounded-lg border border-transparent px-2 py-0.5 text-[12.5px] leading-[1.35] font-medium hover:bg-card"
                class=("on", move || here.get())
                aria-current=move || here.get().then_some("page")
            >
                <span class="pt-px text-mute" class=("text-[#2f8a43]!", move || is_done.get())>
                    <Icon d=Signal::derive(move || if is_done.get() { CHECK } else { FILE }) />
                </span>
                {title}
            </a>
        </li>
    }.into_any()
}
