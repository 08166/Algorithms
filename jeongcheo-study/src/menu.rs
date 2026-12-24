use crate::{header::{Exams, Views}, icon::{self, *}, model::{Course, Exam, Lesson, Ui}};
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
                <summary class="flex min-h-[35px] list-none items-center gap-2.5 rounded-[9px] px-2 py-1 text-[13.8px] leading-tight font-semibold hover:bg-pale/50 [&::-webkit-details-marker]:hidden" class=("text-brick", move || is_here.get())>
                    <span class="text-mute transition-transform group-open:rotate-90 [&_svg]:size-3"><Icon d=RIGHT /></span>
                    <span class="text-mute" class=("text-spark!", move || is_here.get())><Icon d=icon::course(&c.icon) /></span>
                    <span class="min-w-0">{format!("{:02}. {}", i + 1, c.title)}</span>
                    <span class="ml-auto shrink-0 text-[12px] font-medium whitespace-nowrap text-mute">{move || format!("{}/{total}", count())}</span>
                </summary>
                <ul class="mb-1.5 ml-3.5">
                    {c.lessons.into_iter().map(|e| entry(lessons, current, done, e.id, e.title, &ui.soon)).collect_view()}
                </ul>
            </details>
        }
    }).collect_view();

    view! {
        <aside
            class="z-20 flex-col p-3.5 max-xl:fixed max-xl:inset-y-0 max-xl:left-0 max-xl:w-[300px] max-xl:border-r max-xl:border-line max-xl:bg-paper max-xl:pt-[calc(var(--head)+12px)] max-xl:shadow-pop xl:flex xl:min-h-0 xl:border-r xl:border-line/70 xl:pt-[18px] xl:pb-4"
            class=("hidden", move || !open.get())
            class=("flex", move || open.get())
        >
            <div class="mb-3 flex flex-wrap gap-2 xl:hidden">
                <Exams exams=exams exam=exam current=current label=ui.exam.clone() />
                <div class="md:hidden"><Views diagram=diagram ui=ui.clone() /></div>
            </div>
            <p class="flex h-8 items-center gap-2.5 px-2 text-[15.5px] font-bold tracking-[-0.02em]">
                <span class="text-spark"><Icon d=BOOK /></span>
                {ui.course.clone()}
                <span class="ml-auto text-[12px] font-medium tracking-normal text-mute">{ui.count.replace("{n}", &ready.to_string())}</span>
            </p>
            <nav class="min-h-0 flex-1 overflow-y-auto pt-2 [scrollbar-width:thin]" aria-label=ui.course>{folders}</nav>
            <p class="panel mt-3 flex h-11 shrink-0 items-center gap-3 rounded-xl px-3.5 text-[13px]">
                <b class="font-semibold">{ui.progress}</b>
                <span class="h-1.5 min-w-0 flex-1 overflow-hidden rounded-full bg-pale"><i class="block h-full rounded-full bg-leafy" style:width=move || format!("{:.1}%", finished() as f64 * 100.0 / ready.max(1) as f64)></i></span>
                <span class="font-medium text-mute">{move || format!("{} / {ready}", finished())}</span>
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
    const BRANCH: &str = "relative border-l border-edge/70 pl-[11px] last:border-transparent before:absolute before:top-0 before:-left-px before:h-[17px] before:w-2 before:border-b before:border-l before:border-edge/70";
    const ROW: &str = "flex min-h-[33px] items-center gap-2.5 rounded-[9px] px-2 py-1.5 text-[13.5px] leading-[1.25]";
    if !lessons.with_value(|all| all.iter().any(|l| l.id == id)) {
        return view! { <li class=BRANCH><span class=format!("{ROW} text-mute")><i class="size-3 shrink-0 rounded-full border border-dashed border-edge"></i>{format!("{title} ({soon})")}</span></li> }.into_any();
    }
    let (a, b, href) = (id.clone(), id.clone(), format!("#/{id}/1"));
    let here = Memo::new(move |_| current.get() == a);
    let is_done = Memo::new(move |_| done.with(|d| d.contains(&b)));
    view! {
        <li class=BRANCH>
            <a
                href=href
                class=format!("{ROW} hover:bg-pale/50")
                class=("on", move || here.get())
                aria-current=move || here.get().then_some("page")
            >
                <span
                    class="grid size-3 shrink-0 place-items-center rounded-full border border-edge text-white [&_svg]:size-2"
                    class=(["border-leafy!", "after:size-1.5", "after:rounded-full", "after:bg-leafy"], move || here.get() && !is_done.get())
                    class=(["border-leafy!", "bg-leafy"], move || is_done.get())
                >{move || is_done.get().then(|| view! { <Icon d=CHECK /> })}</span>
                {title}
            </a>
        </li>
    }.into_any()
}
