//! 모의고사 화면. 문제지는 원본 PDF이고, 옆의 답안지에 답을 적는다

use crate::{browser, content::{self, Lang}, icon::*, mock::{self, Area, Format, MockSet, Report, Run, Verdict, Words, CHOICES}, model::Page, pdf};
use leptos::{ev, html, prelude::*, web_sys::js_sys::Date};
use std::time::Duration;

const TICK: Duration = Duration::from_millis(1000);
/// 한 번에 흐를 수 있는 시간. 컴퓨터가 잠들었다 깨어나도 그동안은 세지 않는다
const LONGEST_TICK_MS: f64 = 3000.0;
/// 이만큼 남으면 시계를 눈에 띄게 한다
const HURRY_MS: f64 = 5.0 * 60_000.0;
/// 문제로 옮길 때 문제 위에 남기는 여백. 단위는 포인트
const MARGIN: f64 = 6.0;

/// 시험 하나를 보는 동안 화면들이 함께 쓰는 것
#[derive(Clone, Copy)]
struct Desk {
    set: StoredValue<MockSet>,
    format: StoredValue<Format>,
    words: StoredValue<Words>,
    /// 레슨 id와 이름
    lessons: StoredValue<Vec<(String, String)>>,
    run: RwSignal<Run>,
    large: RwSignal<bool>,
    /// 채점 뒤에 틀린 문제만 넘기기
    only_wrong: RwSignal<bool>,
    /// 좁은 화면에서 답안지를 펼쳤는지
    open: RwSignal<bool>,
    paper: NodeRef<html::Div>,
    side: NodeRef<html::Aside>,
    /// 문제로 옮기느라 스스로 맞춘 높이. 직접 민 것과 구분한다
    placed: StoredValue<i32>,
}

impl Desk {
    fn word(self, pick: fn(&Words) -> &String) -> String {
        self.words.with_value(|w| pick(w).clone())
    }

    fn numbered(self, pick: fn(&Words) -> &String, n: usize) -> String {
        self.word(pick).replace("{n}", &n.to_string())
    }

    fn done(self) -> bool {
        self.run.with(|r| r.done)
    }

    fn current(self) -> usize {
        self.run.with(|r| r.current)
    }

    fn is_right(self, i: usize) -> bool {
        self.run.with(|r| r.answers[i]) == Some(self.set.with_value(|s| s.questions[i].answer))
    }

    fn report(self) -> Report {
        self.set.with_value(|s| self.format.with_value(|f| self.run.with(|r| mock::grade(s, f, &r.answers))))
    }

    /// 같은 답을 다시 누르면 지운다
    fn answer(self, i: usize, choice: usize) {
        self.run.update(|r| if !r.done {
            r.answers[i] = (r.answers[i] != Some(choice)).then_some(choice);
        });
    }

    fn go(self, i: usize) {
        self.run.update(|r| r.current = i);
        self.open.set(false);
        self.scroll(false);
    }

    /// 앞이나 뒤로 한 문제. 옮길 문제가 없으면 None
    fn neighbor(self, forward: bool) -> Option<usize> {
        let (now, all) = (self.current(), self.run.with(|r| r.answers.len()));
        let shown = |i: &usize| !(self.done() && self.only_wrong.get() && self.is_right(*i));
        if forward { (now + 1..all).find(shown) } else { (0..now).rev().find(shown) }
    }

    /// 채점하고 결과를 연다. 문제지는 처음 틀린 문제로 옮긴다
    fn finish(self) {
        self.run.update(|r| r.done = true);
        let missed = untrack(|| (0..self.run.with(|r| r.answers.len())).find(|&i| !self.is_right(i)));
        self.go(missed.unwrap_or(0));
        self.open.set(true);
        if let Some(side) = self.side.get_untracked() { side.set_scroll_top(0); }
    }

    fn restart(self) {
        self.run.set(self.format.with_value(Run::new));
        self.only_wrong.set(false);
        self.go(0);
    }

    /// 문제가 시작하는 높이. 문제지를 넣은 칸의 맨 위에서 잰다
    fn top_of(self, i: usize) -> Option<f64> {
        let host = self.paper.get_untracked()?;
        let (page, column, top) = self.set.with_value(|s| { let q = &s.questions[i]; (q.page, q.column, q.top) });
        let areas = self.set.with_value(|s| areas(s, self.large.get_untracked()));
        let at = if areas.len() > 1 { column } else { 0 };
        let sheet = host.query_selector(&format!("[data-sheet='{page}-{at}']")).ok()??;
        let area = areas[at];
        let from = sheet.get_bounding_client_rect().top() - host.get_bounding_client_rect().top() + f64::from(host.scroll_top());
        Some(from + (top - MARGIN - area[1]) / area[3] * f64::from(sheet.client_height()))
    }

    /// 지금 문제를 보여 준다. 한 쪽씩 볼 때는 이미 보이는 문제면 움직이지 않는다
    fn scroll(self, always: bool) {
        let now = self.run.with_untracked(|r| r.current);
        let (Some(host), Some(top)) = (self.paper.get_untracked(), self.top_of(now)) else { return };
        let (from, height) = (f64::from(host.scroll_top()), f64::from(host.client_height()));
        let visible = (from..from + height * 0.6).contains(&top);
        if always || self.large.get_untracked() || !visible {
            host.set_scroll_top(top.round() as i32);
            self.placed.set_value(host.scroll_top());
        }
    }

    /// 크게 볼 때 문제지를 직접 밀면 위쪽에 보이는 문제가 지금 문제가 된다
    fn follow(self) {
        if !self.large.get_untracked() { return; }
        let Some(host) = self.paper.get_untracked() else { return };
        if host.scroll_top() == self.placed.get_value() { return; }
        let line = f64::from(host.scroll_top()) + f64::from(host.client_height()) * 0.25;
        let count = self.run.with_untracked(|r| r.answers.len());
        let at = (0..count).rev().find(|&i| self.top_of(i).is_some_and(|top| top <= line)).unwrap_or(0);
        if at != self.run.with_untracked(|r| r.current) { self.run.update(|r| r.current = at); }
    }
}

/// 한 쪽을 나누어 보여 줄 영역들
fn areas(set: &MockSet, large: bool) -> Vec<Area> {
    if large { set.paper.columns.clone() } else { vec![[0.0, 0.0, set.paper.size[0], set.paper.size[1]]] }
}

/// 주소에 문제지 id가 있으면 그 시험을, 없으면 목록을 연다
#[component]
pub fn MockPage(set: Memo<String>, exam: String, lang: Lang, page: Page) -> impl IntoView {
    let words = StoredValue::new(mock::load_words(lang));
    let sets = StoredValue::new(mock::load_sets(lang));
    let exam = StoredValue::new(exam);
    let page = StoredValue::new(page);
    move || {
        let found = sets.with_value(|all| all.iter().find(|s| s.id == set.get()).cloned());
        match found.and_then(|s| Some((mock::load_format(&s.exam, lang)?, s))) {
            Some((format, set)) => view! { <Sitting set=set format=format words=words lang=lang /> }.into_any(),
            None => {
                let sets = sets.get_value().into_iter().filter(|s| exam.with_value(|e| *e == s.exam)).collect();
                view! { <Sets sets=sets format=mock::load_format(&exam.get_value(), lang) words=words page=page.get_value() /> }.into_any()
            }
        }
    }
}

/// 시험 방식 한 줄: 문항 수, 시간, 합격 기준
fn rule(format: &Format, words: &Words) -> String {
    words.format.replace("{q}", &format.questions().to_string()).replace("{m}", &format.minutes.to_string())
}

#[component]
fn Sets(sets: Vec<MockSet>, format: Option<Format>, words: StoredValue<Words>, page: Page) -> impl IntoView {
    let w = words.get_value();
    let rule = format.as_ref().map(|f| rule(f, &w));
    let empty = sets.is_empty();
    let cards = sets.into_iter().map(|s| {
        let status = browser::read_run(&s).zip(format.as_ref()).map(|(run, f)| if run.done {
            w.finished.replace("{n}", &points(mock::grade(&s, f, &run.answers).average))
        } else {
            w.resume.replace("{n}", &run.answered().to_string())
        });
        view! {
            <article class="panel min-w-0 p-4">
                <h2 class="text-[15px] font-bold">{s.name}</h2>
                <p class="mt-1 text-mute">{w.not_real.clone()}</p>
                <p class="mt-1 text-mute">{w.source.clone()}": "<a class="underline hover:text-ink" href=s.source.url target="_blank" rel="noopener">{s.source.name}</a></p>
                <div class="mt-4 flex flex-wrap items-center gap-3">
                    <a class="btn-on h-9" href=format!("#/mock/{}", s.id)>{w.open.clone()}<Icon d=RIGHT_ARROW /></a>
                    {status.map(|text| view! { <span class="font-semibold">{text}</span> })}
                </div>
            </article>
        }
    }).collect_view();
    view! {
        <main class="min-h-0 flex-1 overflow-y-auto px-4 py-6 lg:px-6">
            <p class="text-[12.5px] text-mute">{page.name}</p>
            <h1 class="text-2xl font-extrabold lg:text-[30px]">{page.title}</h1>
            <p class="mt-1 max-w-[660px] text-mute">{page.intro}</p>
            <p class="mt-3 font-semibold">{rule}</p>
            {empty.then(|| view! { <p class="mt-6">{w.none.clone()}</p> })}
            <div class="mt-5 grid items-start gap-3 md:grid-cols-2 2xl:grid-cols-3">{cards}</div>
        </main>
    }
}

/// 문제지 하나를 푸는 자리. 처음이면 안내부터, 풀던 것이 있으면 이어서 연다
#[component]
fn Sitting(set: MockSet, format: Format, words: StoredValue<Words>, lang: Lang) -> impl IntoView {
    let saved = browser::read_run(&set);
    let started = RwSignal::new(saved.is_some());
    let lessons = content::load_exams(lang).iter().filter(|e| e.id == set.exam)
        .flat_map(|e| e.entries().map(|l| (l.id.clone(), l.title.clone())).collect::<Vec<_>>()).collect();
    let desk = Desk {
        run: RwSignal::new(saved.unwrap_or_else(|| Run::new(&format))),
        set: StoredValue::new(set),
        format: StoredValue::new(format),
        words,
        lessons: StoredValue::new(lessons),
        large: RwSignal::new(browser::read_large()),
        only_wrong: RwSignal::new(false),
        open: RwSignal::new(false),
        paper: NodeRef::new(),
        side: NodeRef::new(),
        placed: StoredValue::new(0),
    };
    Effect::new(move |_| if started.get() {
        desk.run.with(|r| desk.set.with_value(|s| browser::write_run(&s.id, r)));
    });
    move || if started.get() {
        view! { <Table desk=desk /> }.into_any()
    } else {
        view! { <Intro desk=desk start=move || started.set(true) /> }.into_any()
    }
}

#[component]
fn Intro(desk: Desk, start: impl Fn() + 'static) -> impl IntoView {
    let w = desk.words.get_value();
    let s = desk.set.get_value();
    view! {
        <main class="min-h-0 flex-1 overflow-y-auto px-4 py-6 lg:px-6">
            <a class="inline-flex items-center gap-2 text-mute hover:text-ink" href="#/mock"><Icon d=LEFT_ARROW />{w.back.clone()}</a>
            <h1 class="mt-3 text-2xl font-extrabold lg:text-[30px]">{s.name}</h1>
            <p class="mt-1 text-mute">{w.not_real.clone()}</p>
            <p class="mt-4 font-semibold">{desk.format.with_value(|f| rule(f, &w))}</p>
            <ul class="mt-4 max-w-[660px] list-disc space-y-1.5 pl-5 text-[14px]">
                {w.about.iter().map(|line| view! { <li>{line.clone()}</li> }).collect_view()}
            </ul>
            <p class="mt-4 text-mute">
                {w.source.clone()}": "<a class="underline hover:text-ink" href=s.source.url target="_blank" rel="noopener">{s.source.name}</a>
                ", "<a class="underline hover:text-ink" href=s.pdf target="_blank" rel="noopener">{w.original.clone()}</a>
            </p>
            <button class="btn-on mt-6 h-10 text-[14px]" on:click=move |_| start()>{w.start.clone()}<Icon d=RIGHT_ARROW /></button>
        </main>
    }
}

/// 왼쪽에 문제지, 오른쪽에 답안지. 좁은 화면에서는 문제지 아래에 지금 문제의 답만 두고 답안지는 펼쳐 본다
#[component]
fn Table(desk: Desk) -> impl IntoView {
    start_clock(desk);
    let keys = window_event_listener(ev::keydown, move |e| {
        if e.meta_key() || e.ctrl_key() || e.alt_key() || browser::is_typing(false) { return; }
        match e.key().as_str() {
            "ArrowLeft" => if let Some(i) = untrack(|| desk.neighbor(false)) { desk.go(i) },
            "ArrowRight" => if let Some(i) = untrack(|| desk.neighbor(true)) { desk.go(i) },
            key => if let Some(n) = key.parse().ok().filter(|n| (1..=CHOICES).contains(n)) {
                desk.answer(untrack(|| desk.current()), n);
            },
        }
    });
    on_cleanup(move || keys.remove());

    let done = Memo::new(move |_| desk.done());
    let current = Memo::new(move |_| desk.current());
    view! {
        <main class="grid h-[calc(100dvh-47px)] min-h-0 grid-rows-[auto_minmax(0,1fr)_auto] gap-2 p-2 lg:grid-cols-[minmax(0,1fr)_380px] lg:grid-rows-[auto_minmax(0,1fr)] lg:gap-3 lg:p-2.5">
            <Toolbar desk=desk />
            <Paper desk=desk />
            <aside
                node_ref=desk.side
                class="panel min-h-0 overflow-y-auto max-lg:fixed max-lg:inset-x-0 max-lg:top-[47px] max-lg:bottom-0 max-lg:z-20 max-lg:rounded-none lg:col-start-2 lg:row-span-2 lg:row-start-1"
                class=("max-lg:hidden", move || !desk.open.get())
            >
                {move || if done.get() {
                    view! {
                        <Score desk=desk />
                        <div class="border-t border-line p-4 max-lg:hidden">{move || view! { <Explain desk=desk i=current.get() /> }}</div>
                        <Marks desk=desk />
                    }.into_any()
                } else {
                    view! { <AnswerSheet desk=desk /> }.into_any()
                }}
            </aside>
            <div class="panel max-h-[46dvh] overflow-y-auto p-2.5 lg:hidden">
                {move || {
                    let i = current.get();
                    if done.get() { view! { <Explain desk=desk i=i /> }.into_any() } else { view! { <Bar desk=desk i=i /> }.into_any() }
                }}
            </div>
        </main>
    }
}

/// 화면을 보고 있을 때만 시간이 흐른다. 다 쓰면 제출한다
fn start_clock(desk: Desk) {
    let last = StoredValue::new(Date::now());
    let tick = move || {
        let now = Date::now();
        let passed = (now - last.get_value()).clamp(0.0, LONGEST_TICK_MS);
        last.set_value(now);
        if document().hidden() || desk.run.with_untracked(|r| r.done) { return; }
        desk.run.update(|r| r.left_ms = (r.left_ms - passed).max(0.0));
        if desk.run.with_untracked(|r| r.left_ms <= 0.0) { desk.finish(); }
    };
    if let Ok(clock) = set_interval_with_handle(tick, TICK) { on_cleanup(move || clock.clear()); }
}

#[component]
fn Toolbar(desk: Desk) -> impl IntoView {
    let w = desk.words.get_value();
    let s = desk.set.get_value();
    let pick = move |large: bool| {
        browser::write_large(large);
        desk.large.set(large);
    };
    view! {
        <div class="flex min-w-0 flex-wrap items-center gap-x-3 gap-y-1.5 px-1">
            <a class="field px-[7px]" href="#/mock" aria-label=w.back.clone()><Icon d=LEFT_ARROW /></a>
            <div class="min-w-0 flex-1 leading-tight">
                <h1 class="truncate text-[14px] font-bold">{s.name}</h1>
                <p class="truncate text-[11px] text-mute">
                    {w.source.clone()}": "<a class="underline hover:text-ink" href=s.source.url target="_blank" rel="noopener">{s.source.name}</a>
                    ", "<a class="underline hover:text-ink" href=s.pdf target="_blank" rel="noopener">{w.original.clone()}</a>
                </p>
            </div>
            <div class="switch" role="group" aria-label=w.zoom.clone()>
                {[(false, w.pages.clone()), (true, w.columns.clone())].map(|(large, text)| view! {
                    <button class=("on", move || desk.large.get() == large) aria-pressed=move || (desk.large.get() == large).to_string() on:click=move |_| pick(large)>{text}</button>
                }).into_iter().collect_view()}
            </div>
        </div>
    }
}

/// 원본 PDF. 크게 볼 때는 단을 읽는 순서대로 세로로 잇는다
#[component]
fn Paper(desk: Desk) -> impl IntoView {
    let ready = RwSignal::new(None);
    Effect::new(move |_| {
        desk.large.track();
        // 바뀐 크기의 쪽들이 화면에 놓인 다음에 그린다
        let Some(host) = desk.paper.get() else { return };
        desk.set.with_value(|s| pdf::draw(&host, &s.pdf, ready));
        desk.scroll(true);
    });
    let sheets = move || {
        let large = desk.large.get();
        let (areas, pages, key) = desk.set.with_value(|s| (areas(s, large), s.pages, s.paper.key.clone()));
        (1..=pages).flat_map(|page| areas.clone().into_iter().enumerate().map(move |(i, area)| (page, i, area))).map(|(page, i, area)| {
            let [x, y, width, height] = area;
            let cover = (page == key.page && key.area[0] >= x && key.area[0] < x + width).then(|| {
                let [kx, ky, kw, kh] = key.area;
                let style = format!(
                    "left:{}%;top:{}%;width:{}%;height:{}%",
                    (kx - x) / width * 100.0, (ky - y) / height * 100.0, kw / width * 100.0, kh / height * 100.0,
                );
                view! {
                    <div class="absolute grid place-items-center bg-[#eeeae3] p-2 text-center font-semibold text-[#4a453e]" class:hidden=move || desk.done() style=style>
                        {desk.word(|w| &w.hidden_key)}
                    </div>
                }
            });
            view! {
                <div
                    class="relative mx-auto bg-white"
                    class=(["mb-3", "max-w-[1000px]"], !large)
                    class=("max-w-[640px]", large)
                    data-sheet=format!("{page}-{i}")
                    style=format!("aspect-ratio:{width}/{height}")
                >
                    <canvas class="block size-full" data-page=page data-box=format!("{x},{y},{width}") aria-hidden="true" />
                    {cover}
                </div>
            }
        }).collect_view()
    };
    view! {
        <div class="relative min-h-0 min-w-0">
            <div node_ref=desk.paper class="h-full overflow-y-auto rounded-xl border-[0.5px] border-line bg-card" tabindex="0" role="region" aria-label=desk.set.with_value(|s| s.name.clone()) on:scroll=move |_| desk.follow()>
                {sheets}
                // 마지막 문제도 맨 위까지 올릴 수 있게 비워 둔다
                <div class="h-[70%]" class:hidden=move || !desk.large.get()></div>
            </div>
            <p class="pointer-events-none absolute inset-x-0 top-6 text-center" role="status">
                {move || (ready.get() != Some(true)).then(|| {
                    let text = if ready.get().is_none() { desk.word(|w| &w.loading) } else { desk.word(|w| &w.failed) };
                    view! { <span class="pill inline-flex bg-panel">{text}</span> }
                })}
            </p>
        </div>
    }
}

/// 보기 번호 네 개
#[component]
fn Choices(desk: Desk, i: usize, #[prop(optional)] big: bool) -> impl IntoView {
    let label = desk.numbered(|w| &w.choice, i + 1);
    (1..=CHOICES).map(|c| {
        let on = move || desk.run.with(|r| r.answers[i] == Some(c));
        view! {
            <button
                class="grid place-items-center rounded-full border font-bold"
                class=(["size-11", "max-[359px]:size-9", "text-[15px]"], big)
                class=(["size-8", "text-[12px]"], !big)
                class=(["border-ink", "bg-ink", "text-paper"], on)
                class=(["border-edge", "bg-card", "hover:bg-leaf"], move || !on())
                aria-label=label.replace("{c}", &c.to_string())
                aria-pressed=move || on().to_string()
                on:click=move |_| desk.answer(i, c)
            >{c}</button>
        }
    }).collect_view()
}

/// 다시 볼 문제 표시
#[component]
fn Flag(desk: Desk, i: usize) -> impl IntoView {
    let on = move || desk.run.with(|r| r.flags[i]);
    let label = format!("{}, {}", desk.numbered(|w| &w.question, i + 1), desk.word(|w| &w.flag));
    view! {
        <button
            class="grid size-8 shrink-0 place-items-center rounded-lg border"
            class=(["border-edge", "bg-recap"], on)
            class=(["border-transparent", "text-mute", "hover:border-line"], move || !on())
            title=desk.word(|w| &w.flag)
            aria-label=label
            aria-pressed=move || on().to_string()
            on:click=move |_| desk.run.update(|r| r.flags[i] = !r.flags[i])
        ><Icon d=FLAG /></button>
    }
}

#[component]
fn Clock(desk: Desk) -> impl IntoView {
    let left = Memo::new(move |_| desk.run.with(|r| (r.left_ms / 1000.0).ceil() as u32));
    let hurry = Memo::new(move |_| desk.run.with(|r| r.left_ms <= HURRY_MS));
    view! {
        <span class="pill tabular-nums" class=("bg-bad", move || hurry.get()) role="timer" aria-label=desk.word(|w| &w.time)>
            <Icon d=CLOCK />{move || format!("{:02}:{:02}", left.get() / 60, left.get() % 60)}
        </span>
    }
}

fn answered(desk: Desk) -> impl Fn() -> String + Copy {
    let text = StoredValue::new(desk.word(|w| &w.answered));
    move || desk.run.with(|r| text.with_value(|t| t.replace("{a}", &r.answered().to_string()).replace("{b}", &r.answers.len().to_string())))
}

/// 좁은 화면 아래: 지금 문제의 답과 앞뒤 이동
#[component]
fn Bar(desk: Desk, i: usize) -> impl IntoView {
    view! {
        <div class="mb-2 flex items-center gap-2">
            <Clock desk=desk />
            <div class="ml-auto"><Flag desk=desk i=i /></div>
            <button class="btn h-8" on:click=move |_| desk.open.set(true)><Icon d=LIST />{desk.word(|w| &w.sheet)}<span class="text-mute tabular-nums">{move || desk.run.with(|r| format!("{}/{}", r.answered(), r.answers.len()))}</span></button>
        </div>
        <div class="flex items-center justify-between gap-1.5">
            <Step desk=desk forward=false />
            <b class="text-[14px] whitespace-nowrap tabular-nums">{desk.numbered(|w| &w.number, i + 1)}</b>
            <div class="flex gap-1.5"><Choices desk=desk i=i big=true /></div>
            <Step desk=desk forward=true />
        </div>
    }
}

/// 앞 문제나 뒤 문제로 가는 단추
#[component]
fn Step(desk: Desk, forward: bool) -> impl IntoView {
    let label = if forward { desk.word(|w| &w.next) } else { desk.word(|w| &w.previous) };
    view! {
        <button
            class="btn h-9 shrink-0 px-2"
            aria-label=label
            disabled=move || desk.neighbor(forward).is_none()
            on:click=move |_| if let Some(i) = untrack(|| desk.neighbor(forward)) { desk.go(i) }
        ><Icon d=if forward { RIGHT_ARROW } else { LEFT_ARROW } /></button>
    }
}

/// 답안지를 덮은 화면을 닫는 단추. 넓은 화면에서는 늘 보이므로 필요 없다
#[component]
fn Close(desk: Desk) -> impl IntoView {
    view! { <button class="btn h-8 lg:hidden" on:click=move |_| desk.open.set(false)>{desk.word(|w| &w.close)}</button> }
}

/// 되돌릴 수 없는 일을 하기 전에 그 자리에서 한 번 묻는다
#[component]
fn Ask(desk: Desk, label: String, question: String, #[prop(into)] detail: Signal<String>, yes: Callback<()>) -> impl IntoView {
    let asking = RwSignal::new(false);
    let label = StoredValue::new(label);
    let question = StoredValue::new(question);
    move || if asking.get() {
        view! {
            <div class="w-full rounded-lg border border-edge bg-card p-3" role="group" aria-label=question.get_value()>
                <p class="font-bold">{question.get_value()}</p>
                <p class="mt-1 text-mute">{move || detail.get()}</p>
                <div class="mt-2.5 flex gap-2">
                    <button class="btn-on h-9" on:click=move |_| { asking.set(false); yes.run(()); }>{label.get_value()}</button>
                    <button class="btn h-9" on:click=move |_| asking.set(false)>{desk.word(|w| &w.keep)}</button>
                </div>
            </div>
        }.into_any()
    } else {
        view! { <button class="btn h-9" on:click=move |_| asking.set(true)>{label.get_value()}</button> }.into_any()
    }
}

#[component]
fn AnswerSheet(desk: Desk) -> impl IntoView {
    let left = Signal::derive(move || desk.run.with(|r| {
        let blank = r.answers.len() - r.answered();
        let flagged = r.flags.iter().filter(|f| **f).count();
        desk.word(|w| &w.confirm_left).replace("{n}", &blank.to_string()).replace("{f}", &flagged.to_string())
    }));
    let size = desk.format.with_value(|f| f.per_subject);
    let subjects = desk.format.with_value(|f| f.subjects.clone());
    view! {
        <div class="sticky top-0 z-10 flex flex-wrap items-center gap-2 border-b border-line bg-panel p-3">
            <Clock desk=desk />
            <span class="font-semibold tabular-nums">{answered(desk)}</span>
            <div class="ml-auto flex gap-2"><Close desk=desk /></div>
            <Ask desk=desk label=desk.word(|w| &w.submit) question=desk.word(|w| &w.confirm) detail=left yes=Callback::new(move |()| desk.finish()) />
        </div>
        {subjects.into_iter().enumerate().map(|(s, name)| view! {
            <section class="p-3">
                <h2 class="cap mb-1.5">{name}</h2>
                <ol>
                    {(s * size..(s + 1) * size).map(|i| {
                        let here = Memo::new(move |_| desk.current() == i);
                        view! {
                            <li class="flex items-center gap-1.5 rounded-lg px-1 py-[3px]" class=("bg-done", move || here.get())>
                                <button class="h-8 w-14 shrink-0 rounded-lg text-left font-bold tabular-nums hover:underline" aria-current=move || here.get().then_some("true") aria-label=desk.numbered(|w| &w.question, i + 1) on:click=move |_| desk.go(i)>{desk.numbered(|w| &w.number, i + 1)}</button>
                                <div class="flex flex-1 justify-evenly"><Choices desk=desk i=i /></div>
                                <Flag desk=desk i=i />
                            </li>
                        }
                    }).collect_view()}
                </ol>
            </section>
        }).collect_view()}
    }
}

/// 소수점 아래는 있을 때만 한 자리
fn points(n: f64) -> String {
    let text = format!("{n:.1}");
    text.strip_suffix(".0").map(str::to_string).unwrap_or(text)
}

/// 합격 여부와 과목별 점수
#[component]
fn Score(desk: Desk) -> impl IntoView {
    let report = untrack(|| desk.report());
    let w = desk.words.get_value();
    let (verdict, passed) = match report.verdict {
        Verdict::Pass => (w.pass.clone(), true),
        Verdict::Low => (w.low.clone(), false),
        Verdict::Floor => (w.floor.clone(), false),
    };
    let time_up = desk.run.with_untracked(|r| r.left_ms <= 0.0);
    let size = desk.format.with_value(|f| f.per_subject);
    let subjects = desk.format.with_value(|f| f.subjects.clone());
    view! {
        <div class="p-4">
            <div class="flex items-start gap-2">
                <h2 class="flex-1 text-[17px] font-extrabold" role="status">{verdict}</h2>
                <Close desk=desk />
            </div>
            {time_up.then(|| view! { <p class="mt-1 text-mute">{w.time_up.clone()}</p> })}
            <p class="mt-2 flex items-baseline justify-between text-[15px] font-bold">
                {w.average.clone()}<span class="rounded-md px-1.5 tabular-nums" class=("bg-leaf", passed) class=("bg-bad", !passed)>{w.points.replace("{n}", &points(report.average))}</span>
            </p>
            <ul class="mt-2 space-y-1">
                {subjects.into_iter().zip(report.right).zip(report.points).map(|((name, right), score)| view! {
                    <li class="flex justify-between gap-3"><span>{name}</span><span class="font-semibold whitespace-nowrap tabular-nums">{format!("{right}/{size}, {}", w.points.replace("{n}", &points(score)))}</span></li>
                }).collect_view()}
            </ul>
            <div class="mt-3 flex flex-wrap items-center gap-2">
                <button class="btn h-9" class=("bg-leaf", move || desk.only_wrong.get()) aria-pressed=move || desk.only_wrong.get().to_string() on:click=move |_| desk.only_wrong.update(|o| *o = !*o)>
                    <Icon d=Signal::derive(move || if desk.only_wrong.get() { CHECK } else { LIST }) />{w.only_wrong.clone()}
                </button>
                <Ask desk=desk label=w.again.clone() question=w.again_confirm.clone() detail=String::new() yes=Callback::new(move |()| desk.restart()) />
            </div>
        </div>
    }
}

/// 맞음, 틀림, 답하지 않음. 색과 함께 기호로도 구분한다
fn mark(desk: Desk, i: usize) -> (&'static str, &'static str, String) {
    if desk.is_right(i) {
        ("○", "bg-leaf", desk.word(|w| &w.correct))
    } else if desk.run.with(|r| r.answers[i]).is_some() {
        ("×", "bg-bad", desk.word(|w| &w.wrong))
    } else {
        ("–", "bg-card", desk.word(|w| &w.blank))
    }
}

/// 채점한 문제 번호들. 누르면 그 문제와 해설로 간다
#[component]
fn Marks(desk: Desk) -> impl IntoView {
    let size = desk.format.with_value(|f| f.per_subject);
    let subjects = desk.format.with_value(|f| f.subjects.clone());
    view! {
        <div class="space-y-4 border-t border-line p-4">
            {subjects.into_iter().enumerate().map(|(s, name)| view! {
                <section>
                    <h2 class="cap mb-1.5">{name}</h2>
                    <div class="grid grid-cols-5 gap-1.5 sm:grid-cols-10 lg:grid-cols-7">
                        {(s * size..(s + 1) * size).map(|i| {
                            let (sign, color, text) = untrack(|| mark(desk, i));
                            let here = Memo::new(move |_| desk.current() == i);
                            view! {
                                <button
                                    class=format!("flex h-9 items-center justify-center gap-1 rounded-lg border font-bold tabular-nums {color}")
                                    class=(["border-ink", "outline", "outline-ink"], move || here.get())
                                    class=("border-line", move || !here.get())
                                    aria-label=format!("{}, {text}", desk.numbered(|w| &w.question, i + 1))
                                    aria-current=move || here.get().then_some("true")
                                    on:click=move |_| desk.go(i)
                                >{i + 1}<span aria-hidden="true">{sign}</span></button>
                            }
                        }).collect_view()}
                    </div>
                </section>
            }).collect_view()}
        </div>
    }
}

/// 한 문제의 해설: 보기마다 맞거나 틀린 이유
#[component]
fn Explain(desk: Desk, i: usize) -> impl IntoView {
    let q = desk.set.with_value(|s| s.questions[i].clone());
    let mine = desk.run.with_untracked(|r| r.answers[i]);
    let (_, color, text) = untrack(|| mark(desk, i));
    let title = desk.lessons.with_value(|all| all.iter().find(|l| l.0 == q.lesson).map(|l| l.1.clone()));
    view! {
        <div class="flex items-center gap-2">
            <h2 class="text-[15px] font-extrabold">{desk.numbered(|w| &w.question, i + 1)}</h2>
            <span class=format!("pill {color}")>{text}</span>
            <div class="ml-auto flex gap-1.5">
                <button class="btn h-9 px-2 lg:hidden" aria-label=desk.word(|w| &w.sheet) on:click=move |_| desk.open.set(true)><Icon d=LIST /></button>
                <Step desk=desk forward=false /><Step desk=desk forward=true />
            </div>
        </div>
        <ol class="mt-2.5 space-y-1.5" lang="ko">
            {q.notes.into_iter().enumerate().map(|(n, note)| {
                let (right, picked) = (n + 1 == q.answer, mine == Some(n + 1));
                let tags = [(right, desk.word(|w| &w.right_answer)), (picked, desk.word(|w| &w.your_answer))];
                view! {
                    <li class="flex gap-2 rounded-lg border p-2" class=(["border-leafy", "bg-done"], right) class=(["border-line", "bg-bad"], picked && !right) class=("border-line", !right && !picked)>
                        <b class="grid size-[22px] shrink-0 place-items-center rounded-full border border-edge bg-card text-[11px]">{n + 1}</b>
                        <p class="min-w-0 leading-[1.55]">
                            {tags.into_iter().filter(|t| t.0).map(|t| view! { <b class="mr-1.5 underline">{t.1}</b> }).collect_view()}{note}
                        </p>
                    </li>
                }
            }).collect_view()}
        </ol>
        {title.map(|title| view! {
            <p class="mt-2.5">{desk.word(|w| &w.lesson)}": "<a class="font-bold underline" href=format!("#/{}/1", q.lesson)>{title}</a></p>
        })}
    }
}
