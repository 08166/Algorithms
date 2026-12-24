use crate::{browser::{self, open_home}, content::Lang, icon::*, model::{Exam, Lesson, Ui}};
use leptos::{ev, html, prelude::*};

const REPO: &str = "https://github.com/08166/Algorithms";
const MAX_RESULTS: usize = 8;

/// 위쪽 줄: 로고, 시험, 화면 이동, 보기 방식, 검색, 언어, 밝기
#[component]
pub fn Header(
    exams: StoredValue<Vec<Exam>>,
    exam: RwSignal<String>,
    current: Memo<String>,
    diagram: RwSignal<bool>,
    lessons: StoredValue<Vec<Lesson>>,
    page: Memo<String>,
    learn_link: Memo<String>,
    lang: RwSignal<Lang>,
    dark: RwSignal<bool>,
    menu_open: RwSignal<bool>,
    ui: Ui,
) -> impl IntoView {
    let tabs = tabs(&ui);
    let is_learn = Memo::new(move |_| page.get().is_empty());

    view! {
        <header class="sticky top-0 z-30 flex h-[var(--head)] shrink-0 items-center gap-2 border-b border-line bg-paper px-2.5 xl:px-[22px]">
            <button class="field w-[38px] justify-center xl:hidden" aria-label=ui.menu.clone() aria-expanded=move || menu_open.get().to_string() on:click=move |_| menu_open.update(|o| *o = !*o)><Icon d=MENU /></button>
            <a href="#/" class="flex items-center gap-3 text-[17px] font-bold tracking-[-0.02em] whitespace-nowrap max-xl:gap-2 xl:text-[18px]">
                <Logo /><span class="max-[430px]:sr-only">{ui.site.clone()}</span>
            </a>
            <div class="ml-2 hidden md:block"><Exams exams=exams exam=exam current=current label=ui.exam.clone() /></div>
            <nav class="ml-2 hidden gap-1 whitespace-nowrap xl:flex max-[1799px]:[&_.tab]:px-3 max-[1599px]:[&_.icon]:hidden max-[1399px]:gap-0 max-[1399px]:[&_.tab]:px-2 max-[1399px]:[&_.tab]:text-[13.5px] min-[1800px]:ml-6">
                <a class="tab" class=("on", move || is_learn.get()) href=move || learn_link.get()><Icon d=BOOK />{ui.learn_tab.clone()}</a>
                {tabs.into_iter().map(|(id, icon, name)| view! {
                    <a class="tab" class=("on", move || page.get() == id) href=format!("#/{id}")><Icon d=icon />{name}</a>
                }).collect_view()}
            </nav>
            <div class="ml-auto flex items-center gap-2">
                <div class="max-md:hidden" class:hidden=move || !is_learn.get()><Views diagram=diagram ui=ui.clone() /></div>
                // 좁은 화면에서는 다른 보기로 바꾸는 단추 하나만 둔다
                <button class="field w-[38px] justify-center md:hidden" class:hidden=move || !is_learn.get() aria-label=ui.view.clone() on:click=move |_| diagram.update(|d| *d = !*d)>
                    <Icon d=Signal::derive(move || if diagram.get() { FILE } else { LAYERS }) />
                </button>
                <Search lessons=lessons label=ui.search.clone() empty=ui.no_result.clone() />
                <Languages lang=lang label=ui.language.clone() />
                <button class="field w-[38px] justify-center" aria-label=ui.theme aria-pressed=move || dark.get().to_string() on:click=move |_| { dark.update(|d| *d = !*d); browser::write_dark(dark.get_untracked()); }>
                    <Icon d=Signal::derive(move || if dark.get() { SUN } else { MOON }) />
                </button>
                <a href=REPO target="_blank" rel="noopener" class="hidden pl-1 leading-tight 2xl:block">
                    <small class="block text-[11px] text-mute">{ui.code.clone()}</small>
                    <b class="text-[12.5px] font-bold">"GitHub"</b>
                </a>
            </div>
        </header>
    }
}

/// 레슨이 아닌 화면들: 주소, 아이콘, 이름
fn tabs(ui: &Ui) -> [(&'static str, &'static str, String); 4] {
    [("past", LIST, ui.past.name.clone()), ("mock", CLOCK, ui.mock.name.clone()), ("practice", PENCIL, ui.practice.name.clone()), ("cheatsheets", GRID, ui.cheatsheets.name.clone())]
}

/// 좁은 화면에서 위쪽 줄 아래에 놓는 화면 이동. 넓은 화면에서는 위쪽 줄에 들어 있다
#[component]
pub fn Tabs(page: Memo<String>, learn_link: Memo<String>, ui: Ui) -> impl IntoView {
    const LOOK: &str = "flex h-10 flex-1 items-center justify-center border-b-2 border-transparent px-1.5 text-[13.5px] font-medium whitespace-nowrap text-mute";
    let here = move |id: &'static str| Memo::new(move |_| page.get() == id);
    let learn = here("");
    view! {
        <nav class="sticky top-[var(--head)] z-20 flex shrink-0 overflow-x-auto border-b border-line bg-paper px-1 [scrollbar-width:none] xl:hidden">
            <a class=LOOK class=(["border-leafy!", "text-brick!", "font-semibold!"], move || learn.get()) aria-current=move || learn.get().then_some("page") href=move || learn_link.get()>{ui.learn_tab.clone()}</a>
            {tabs(&ui).into_iter().map(|(id, _, name)| {
                let here = here(id);
                view! { <a class=LOOK class=(["border-leafy!", "text-brick!", "font-semibold!"], move || here.get()) aria-current=move || here.get().then_some("page") href=format!("#/{id}")>{name}</a> }
            }).collect_view()}
        </nav>
    }
}

/// 준비하는 시험 고르기. 보던 레슨이 새 시험에 없으면 첫 레슨으로 간다
#[component]
pub fn Exams(exams: StoredValue<Vec<Exam>>, exam: RwSignal<String>, current: Memo<String>, label: String) -> impl IntoView {
    let pick = move |e: &Exam| {
        if !e.has(&current.get_untracked()) { open_home(); }
        exam.set(e.id.clone());
    };
    view! {
        <div class="switch" role="group" aria-label=label>
            {exams.get_value().into_iter().map(|e| {
                let name = e.name.clone();
                let e = StoredValue::new(e);
                let on = Memo::new(move |_| e.with_value(|e| e.id == exam.get()));
                view! { <button class=("on", move || on.get()) aria-pressed=move || on.get().to_string() on:click=move |_| e.with_value(pick)>{name}</button> }
            }).collect_view()}
        </div>
    }
}

/// 글로 볼지 다이어그램으로 볼지 고르기
#[component]
pub fn Views(diagram: RwSignal<bool>, ui: Ui) -> impl IntoView {
    view! {
        <div class="switch" role="group" aria-label=ui.view>
            {[(false, FILE, ui.text_view), (true, LAYERS, ui.diagram_view)].map(|(on, icon, text)| view! {
                <button class=("on", move || diagram.get() == on) aria-pressed=move || (diagram.get() == on).to_string() on:click=move |_| diagram.set(on)>
                    <Icon d=icon />{text}
                </button>
            }).into_iter().collect_view()}
        </div>
    }
}

/// 언어 이름을 눌러 고르는 목록
#[component]
pub fn Languages(lang: RwSignal<Lang>, label: String) -> impl IntoView {
    let (open, set_open) = signal(false);
    view! {
        <div class="relative" on:focusout=move |e| if e.related_target().is_none() { set_open.set(false) }>
            <button class="field px-3 text-[12.5px] font-semibold whitespace-nowrap max-[430px]:px-2 max-[430px]:[&_svg:last-child]:hidden" aria-label=label.clone() aria-expanded=move || open.get().to_string() on:click=move |_| set_open.update(|o| *o = !*o)>
                <Icon d=GLOBE />{move || lang.get().code().to_uppercase()}<Icon d=DOWN />
            </button>
            <div class="absolute right-0 z-10 mt-2 w-44 rounded-[14px] border border-line bg-panel p-2 shadow-pop" class:hidden=move || !open.get()>
                <p class="px-2 pb-1 text-[12px] font-medium text-mute">{label}</p>
                {[(Lang::En, "English"), (Lang::Ko, "한국어")].map(|(l, name)| view! {
                    <button
                        class="flex w-full items-center gap-2 rounded-[9px] p-1.5 text-[13.5px] font-medium hover:bg-pale/50"
                        class=(["bg-leaf", "text-brick"], move || lang.get() == l)
                        on:click=move |_| lang.set(l)
                    ><span class="rounded-[7px] border border-line bg-card px-1.5 text-[11px]">{l.code().to_uppercase()}</span>{name}</button>
                }).into_iter().collect_view()}
            </div>
        </div>
    }
}

/// 레슨 이름, 단계 이름, 핵심 문장에서 찾는다
#[component]
fn Search(lessons: StoredValue<Vec<Lesson>>, label: String, empty: String) -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let input = NodeRef::<html::Input>::new();
    let keys = window_event_listener(ev::keydown, move |e| {
        if (e.meta_key() || e.ctrl_key()) && e.code() == "KeyK" {
            e.prevent_default();
            if let Some(i) = input.get() { let _ = i.focus(); }
        }
    });
    on_cleanup(move || keys.remove());

    let results = move || {
        let q = query.get().trim().to_lowercase();
        if q.is_empty() { return None; }
        let has = |text: &str| text.to_lowercase().contains(&q);
        Some(lessons.with_value(|all| {
            let names = all.iter().filter(|l| has(&l.title) || has(&l.term)).map(|l| {
                let title = if l.term.is_empty() { l.title.clone() } else { format!("{} ({})", l.title, l.term) };
                (title, l.subtitle.clone(), format!("#/{}/1", l.id))
            });
            let steps = all.iter().flat_map(|l| {
                l.steps.iter().enumerate()
                    .filter(|(_, s)| has(&s.title) || has(&s.short) || s.key.as_deref().is_some_and(&has))
                    .map(|(i, s)| (s.title.clone(), l.title.clone(), format!("#/{}/{}", l.id, i + 1)))
            });
            names.chain(steps).take(MAX_RESULTS).collect::<Vec<_>>()
        }))
    };

    view! {
        <div class="relative">
            <label class="field w-[38px] px-[10px] focus-within:w-48 focus-within:border-edge min-[1700px]:w-60 min-[1700px]:px-2.5 min-[1800px]:w-[284px]">
                <Icon d=SEARCH />
                <input
                    node_ref=input
                    class="min-w-0 flex-1 bg-transparent outline-none placeholder:text-mute"
                    placeholder=label.clone()
                    aria-label=label
                    prop:value=move || query.get()
                    on:input=move |e| set_query.set(event_target_value(&e))
                    on:keydown=move |e| if e.key() == "Escape" { set_query.set(String::new()) }
                />
                <kbd class="hidden rounded border-[0.5px] border-line bg-panel px-1 text-[11px] font-semibold text-mute min-[1700px]:block">"⌘K"</kbd>
            </label>
            {move || results().map(|list| view! {
                <ul class="absolute right-0 mt-2 max-h-[70vh] w-80 overflow-y-auto rounded-[14px] border border-line bg-panel p-2 shadow-pop max-sm:fixed max-sm:inset-x-2.5 max-sm:w-auto">
                    {list.is_empty().then(|| view! { <li class="p-2 text-mute">{empty.clone()}</li> })}
                    {list.into_iter().map(|(title, sub, href)| view! {
                        <li><a href=href class="block rounded-[9px] p-2 hover:bg-pale/60" on:click=move |_| set_query.set(String::new())>
                            <b class="block font-semibold">{title}</b><span class="text-[12.5px] text-mute">{sub}</span>
                        </a></li>
                    }).collect_view()}
                </ul>
            })}
        </div>
    }
}
