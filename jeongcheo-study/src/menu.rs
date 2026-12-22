use crate::{content::Lang, model::{Course, Lesson, Ui}, theme};
use leptos::prelude::*;
use std::collections::HashSet;

/// 왼쪽 코스 메뉴: 과목 폴더 안에 레슨이 들어 있다
#[component]
pub fn Menu(
    courses: StoredValue<Vec<Course>>,
    lessons: StoredValue<Vec<Lesson>>,
    current: Memo<String>,
    done: ReadSignal<HashSet<String>>,
    ui: Ui,
    lang: RwSignal<Lang>,
) -> impl IntoView {
    let (open, set_open) = signal(false);
    // 다른 레슨으로 이동하면 휴대폰 메뉴를 닫는다
    Effect::new(move |_| { current.track(); set_open.set(false); });
    let (soon, progress) = (ui.soon.clone(), ui.progress.clone());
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
            <details class="group mb-1" prop:open=move || is_here.get()>
                <summary class="flex cursor-pointer list-none items-center gap-2 rounded-lg p-2 text-sm font-bold hover:bg-card">
                    <span class="text-mute transition-transform group-open:rotate-90">"›"</span>
                    <span class="h-3 w-4 rounded-sm" style=format!("background:{}", theme::hex(c.color))></span>
                    <span>{format!("{:02}. {}", i + 1, c.title)}</span>
                    <span class="ml-auto text-xs text-mute">{move || format!("{}/{total}", count())}</span>
                </summary>
                <ul class="ml-4 border-l border-line pl-3">
                    {c.lessons.into_iter().map(|e| entry(lessons, current, done, e.id, e.title, &soon)).collect_view()}
                </ul>
            </details>
        }
    }).collect_view();

    view! {
        <aside class="border-b border-line p-3 lg:border-r lg:border-b-0">
            <div class="flex items-center justify-between p-2">
                <a href="#/" class="font-bold">{ui.site}</a>
                <span class="ml-auto flex overflow-hidden rounded-lg border border-line text-xs font-bold">
                    {[(Lang::En, "EN"), (Lang::Ko, "KO")].map(|(l, name)| view! {
                        <button
                            class="px-2 py-1"
                            class=("bg-leaf", move || lang.get() == l)
                            aria-pressed=move || (lang.get() == l).to_string()
                            on:click=move |_| lang.set(l)
                        >{name}</button>
                    }).into_iter().collect_view()}
                </span>
                <button class="rounded ml-2 border border-line px-2 lg:hidden" on:click=move |_| set_open.update(|o| *o = !*o)>{ui.menu}</button>
            </div>
            <nav class="lg:block" class:hidden=move || !open.get() aria-label=ui.course>
                {folders}
                <p class="mt-4 rounded-lg border border-line bg-card p-3 text-sm font-bold">
                    {move || format!("{progress} {} / {ready}", finished())}
                </p>
            </nav>
        </aside>
    }
}

fn entry(
    lessons: StoredValue<Vec<Lesson>>,
    current: Memo<String>,
    done: ReadSignal<HashSet<String>>,
    id: String,
    title: String,
    soon: &str,
) -> AnyView {
    if !lessons.with_value(|all| all.iter().any(|l| l.id == id)) {
        return view! { <li class="p-2 text-sm text-mute">{format!("{title} ({soon})")}</li> }.into_any();
    }
    let (a, b, href) = (id.clone(), id.clone(), format!("#/{id}/1"));
    let here = Memo::new(move |_| current.get() == a);
    view! {
        <li>
            <a
                href=href
                class="block rounded-lg border border-transparent p-2 text-sm hover:bg-card"
                class=(["bg-leaf", "border-ink", "font-bold"], move || here.get())
                aria-current=move || here.get().then_some("page")
            >
                {move || if done.with(|d| d.contains(&b)) { "✓ " } else { "" }}
                {title}
            </a>
        </li>
    }.into_any()
}
