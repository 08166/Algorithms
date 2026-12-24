//! 시간을 재며 푸는 시험 화면. 왼쪽에 문제 하나, 오른쪽에 답안지

use crate::{browser, icon::*, mock::{self, Format, Item, Pdf, Report, Run, Verdict}, paper::{Layouts, PaperView}, question::{choice_key, Bank, Question}};
use leptos::{ev, html, prelude::*, web_sys::js_sys::Date};
use std::time::Duration;

const TICK: Duration = Duration::from_millis(1000);
/// 한 번에 흐를 수 있는 시간. 컴퓨터가 잠들었다 깨어나도 그동안은 세지 않는다
const LONGEST_TICK_MS: f64 = 3000.0;
/// 이만큼 남으면 시계를 눈에 띄게 한다
const HURRY_MS: f64 = 5.0 * 60_000.0;

/// 결과 화면의 주소는 시험 주소 뒤에 이것을 붙인다
pub const RESULT: &str = "result";

/// 시험 한 회의 내용
#[derive(Clone)]
pub struct Round {
    /// 답안을 저장할 이름
    pub id: String,
    pub name: String,
    /// 목록의 주소와 이 시험을 푸는 주소
    pub back: &'static str,
    pub here: String,
    pub items: Vec<Item>,
    pub format: Format,
    /// 원본 문제지가 있으면 출처를 밝히고, 원본으로도 볼 수 있다
    pub pdf: Option<Pdf>,
}

/// 시험을 보는 동안 화면들이 함께 쓰는 것
#[derive(Clone, Copy)]
pub struct Desk {
    pub bank: Bank,
    pub round: StoredValue<Round>,
    pub run: RwSignal<Run>,
    /// 원본 문제지로 보는지
    pub paper: RwSignal<bool>,
    /// 채점 뒤에 틀린 문제만 넘기기
    only_wrong: RwSignal<bool>,
    /// 좁은 화면에서 답안지를 펼쳤는지
    open: RwSignal<bool>,
    /// 제출할지 묻는 창
    asking: NodeRef<html::Dialog>,
    card: NodeRef<html::Div>,
    side: NodeRef<html::Div>,
}

impl Desk {
    pub fn done(self) -> bool {
        self.run.with(|r| r.done)
    }

    fn total(self) -> usize {
        self.round.with_value(|p| p.items.len())
    }

    fn is_right(self, i: usize) -> bool {
        self.run.with(|r| r.answers[i]) == Some(self.round.with_value(|p| p.items[i].answer))
    }

    fn report(self) -> Report {
        self.round.with_value(|p| {
            let key: Vec<usize> = p.items.iter().map(|q| q.answer).collect();
            self.run.with(|r| mock::grade(&key, &p.format, &r.answers))
        })
    }

    /// 정답을 가려 둔 문제가 하나도 없는지
    pub fn all_shown(self) -> bool {
        self.run.with(|r| (0..r.answers.len()).all(|i| r.shown(i)))
    }

    /// 제출한 뒤에도 안 푼 문제에는 정답 대신 풀어 보라는 말을 보여 준다
    pub fn untried(self, i: usize) -> Option<AnyView> {
        self.run.with(|r| r.done && !r.shown(i)).then(|| view! { <p class="mb-4 rounded-xl bg-recap px-3 py-2.5 text-[14px] leading-[1.6] font-semibold">{self.bank.word(|w| &w.untried)}</p> }.into_any())
    }

    /// 맞음, 틀림, 미응답. 색과 함께 기호로도 구분한다
    pub fn mark(self, i: usize) -> (&'static str, &'static str, String) {
        if self.is_right(i) {
            ("○", "bg-done", self.bank.word(|w| &w.correct))
        } else if self.run.with(|r| r.answers[i]).is_some() {
            ("×", "bg-bad", self.bank.word(|w| &w.wrong))
        } else {
            ("–", "bg-card", self.bank.word(|w| &w.blank))
        }
    }

    pub fn answer(self, choice: usize) {
        self.run.update(|r| r.pick(choice));
    }

    fn go(self, i: usize) {
        self.run.update(|r| r.current = i);
        self.open.set(false);
        if let Some(card) = self.card.get_untracked() { card.set_scroll_top(0); }
    }

    /// 앞이나 뒤로 한 문제. 옮길 문제가 없으면 None
    fn neighbor(self, forward: bool) -> Option<usize> {
        let now = self.run.with(|r| r.current);
        let shown = |i: &usize| !(self.done() && self.only_wrong.get() && self.is_right(*i));
        if forward { (now + 1..self.total()).find(shown) } else { (0..now).rev().find(shown) }
    }

    fn step(self, forward: bool) {
        if let Some(i) = untrack(|| self.neighbor(forward)) { self.go(i); }
    }

    fn ask(self) {
        if let Some(dialog) = self.asking.get_untracked() { let _ = dialog.show_modal(); }
    }

    /// 채점해서 저장하고 결과 화면으로 간다. 문제는 처음 틀린 것으로 옮긴다
    fn finish(self) {
        if let Some(dialog) = self.asking.get_untracked() { dialog.close(); }
        let missed = untrack(|| (0..self.total()).find(|&i| !self.is_right(i)));
        self.run.update(|r| { r.done = true; r.current = missed.unwrap_or(0); });
        self.round.with_value(|p| {
            self.run.with_untracked(|r| browser::write_run(&p.id, r));
            browser::clear_run(&p.id);
            browser::open(&format!("{}/{RESULT}", p.here));
        });
    }
}

/// run 부터 이어서 본다. 제출한 답안이면 결과 화면이다
#[component]
pub fn ExamPage(bank: Bank, round: Round, run: Run) -> impl IntoView {
    let desk = Desk {
        bank,
        paper: RwSignal::new(round.pdf.is_some() && browser::read_paper()),
        round: StoredValue::new(round),
        // 좁은 화면에서도 결과를 열면 점수부터 보인다
        open: RwSignal::new(run.done),
        run: RwSignal::new(run),
        only_wrong: RwSignal::new(false),
        asking: NodeRef::new(),
        card: NodeRef::new(),
        side: NodeRef::new(),
    };
    Effect::new(move |_| desk.run.with(|r| desk.round.with_value(|p| browser::write_run(&p.id, r))));
    start_clock(desk);
    let keys = window_event_listener(ev::keydown, move |e| {
        let asking = desk.asking.get_untracked().is_some_and(|d| d.open());
        if asking || e.meta_key() || e.ctrl_key() || e.alt_key() || browser::is_typing(false) { return; }
        match e.key().as_str() {
            "ArrowLeft" => desk.step(false),
            "ArrowRight" => desk.step(true),
            key => if let Some(n) = choice_key(key) { desk.answer(n) },
        }
    });
    on_cleanup(move || keys.remove());

    let done = Memo::new(move |_| desk.done());
    view! {
        <main class="grid h-[calc(100dvh-var(--head))] min-h-0 grid-cols-[minmax(0,1fr)] grid-rows-[auto_minmax(0,1fr)_auto] lg:grid-cols-[minmax(0,1fr)_340px] lg:grid-rows-[auto_minmax(0,1fr)]">
            <TopBar desk=desk />
            {move || match desk.round.with_value(|r| r.pdf.clone()).filter(|_| desk.paper.get()) {
                Some(pdf) => view! {
                    <div class="flex min-h-0 flex-col gap-2 p-2 lg:p-3">
                        <div class="min-h-0 flex-1"><PaperView desk=desk pdf=pdf /></div>
                        <div class="max-lg:hidden"><Controls desk=desk /></div>
                    </div>
                }.into_any(),
                None => view! {
                    <div node_ref=desk.card class="min-h-0 overflow-y-auto sm:p-2.5 lg:p-4">
                        <div class="mx-auto max-w-[860px]">
                            <Card desk=desk />
                            <div class="mt-3 max-lg:hidden"><Controls desk=desk /></div>
                        </div>
                    </div>
                }.into_any(),
            }}
            <aside
                class="min-h-0 lg:py-4 lg:pr-4 max-lg:fixed max-lg:inset-x-0 max-lg:top-[var(--head)] max-lg:bottom-0 max-lg:z-20"
                class=("max-lg:hidden", move || !desk.open.get())
            >
                <div class="panel flex h-full flex-col overflow-hidden max-lg:rounded-none">
                    {move || (!done.get()).then(|| view! { <Legend desk=desk /> })}
                    <div node_ref=desk.side class="min-h-0 flex-1 overflow-y-auto">
                        {move || done.get().then(|| view! { <Score desk=desk /> })}
                        <Cells desk=desk />
                    </div>
                    {move || (!done.get()).then(|| view! { <div class="border-t border-line p-3">
                        <button class="btn-on h-10 w-full justify-center" on:click=move |_| desk.ask()>{desk.bank.word(|w| &w.submit)}</button>
                    </div> })}
                </div>
            </aside>
            <div class="border-t border-line bg-paper p-2.5 lg:hidden"><Controls desk=desk /></div>
            <SubmitDialog desk=desk />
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

/// 위쪽 줄: 회차와 출처, 남은 시간, 진행, 제출
#[component]
fn TopBar(desk: Desk) -> impl IntoView {
    let bank = desk.bank;
    let (name, back, pdf) = desk.round.with_value(|p| (p.name.clone(), p.back, p.pdf.clone()));
    let left = Memo::new(move |_| desk.run.with(|r| (r.left_ms / 1000.0).ceil() as u32));
    let hurry = Memo::new(move |_| desk.run.with(|r| r.left_ms <= HURRY_MS));
    view! {
        <div class="flex min-w-0 flex-wrap items-center gap-x-2.5 gap-y-1.5 border-b border-line px-2.5 py-1.5 sm:flex-nowrap lg:col-span-2 lg:px-4 lg:py-2">
            <a class="field px-[7px]" href=back aria-label=bank.word(|w| &w.back)><Icon d=LEFT_ARROW /></a>
            <div class="min-w-0 flex-1 leading-tight">
                <h1 class="truncate text-[14px] font-bold">{name}</h1>
                {pdf.clone().map(|pdf| view! {
                    <p class="truncate text-[11px] text-mute">
                        {bank.word(|w| &w.source)}": "<a class="underline hover:text-ink" href=pdf.source.url target="_blank" rel="noopener">{pdf.source.name}</a>
                        ", "<a class="underline hover:text-ink" href=pdf.file target="_blank" rel="noopener">{bank.word(|w| &w.original)}</a>
                    </p>
                })}
            </div>
            {pdf.map(|_| view! { <Layouts desk=desk /> })}
            {move || desk.done().then(|| view! {
                <div class="flex items-center justify-between gap-2.5 max-sm:w-full"><span class="pill h-8 bg-recap text-[13px]"><Icon d=CHECK />{bank.word(|w| &w.result)}</span><Again desk=desk /></div>
            })}
            // 좁은 화면에서는 시계부터 다음 줄로 내린다
            <div class="flex items-center gap-2.5 max-sm:w-full" class:hidden=move || desk.done()>
                <span class="pill h-8 text-[13px] tabular-nums" class=("bg-bad", move || hurry.get()) role="timer" aria-label=bank.word(|w| &w.time)>
                    <Icon d=CLOCK />{move || format!("{:02}:{:02}", left.get() / 60, left.get() % 60)}
                </span>
                <span class="whitespace-nowrap text-mute tabular-nums max-sm:flex-1">
                    {bank.word(|w| &w.answered)}" "<b class="text-ink">{move || desk.run.with(|r| r.answered())}</b>{format!(" / {}", desk.total())}
                </span>
                <button class="btn-on h-8 max-lg:px-2.5" on:click=move |_| desk.ask()>{bank.word(|w| &w.submit)}</button>
            </div>
        </div>
    }
}

/// 문제 카드
#[component]
fn Card(desk: Desk) -> impl IntoView {
    let current = Memo::new(move |_| desk.run.with(|r| r.current));
    let done = Memo::new(move |_| desk.done());
    let size = desk.round.with_value(|p| p.format.per_subject);
    let names = StoredValue::new(desk.round.with_value(|p| p.format.subjects.iter().map(|s| s.name.clone()).collect::<Vec<_>>()));
    move || {
        let i = current.get();
        let item = desk.round.with_value(|p| p.items[i].clone());
        let picked = Memo::new(move |_| desk.run.with(|r| r.picked(i)));
        let shown = Memo::new(move |_| desk.run.with(|r| r.shown(i)));
        view! {
            <article class="panel p-2 max-sm:min-h-full max-sm:rounded-none max-sm:border-0 max-sm:shadow-none sm:p-4 lg:p-6">
                <div class="mb-3 flex flex-wrap items-center gap-2 lg:mb-4">
                    <span class="pill bg-leaf" title=names.with_value(|n| n[i / size].clone())>{desk.bank.numbered(|w| &w.subject_at, i / size + 1)}</span>
                    <span class="pill bg-card">{desk.bank.numbered(|w| &w.question, i + 1)}</span>
                    {move || done.get().then(|| {
                        let (sign, color, text) = desk.mark(i);
                        view! { <span class=format!("pill {color}")><span aria-hidden="true">{sign}</span>{text}</span> }
                    })}
                </div>
                {move || desk.untried(i)}
                <Question bank=desk.bank item=item picked=picked shown=shown pick=Callback::new(move |n| desk.answer(n)) />
            </article>
        }
    }
}

/// 체크, 문항 위치, 앞뒤 이동. 좁은 화면에서는 문항 위치를 누르면 답안지가 열린다
#[component]
fn Controls(desk: Desk) -> impl IntoView {
    let bank = desk.bank;
    let flagged = Memo::new(move |_| desk.run.with(|r| r.flags[r.current]));
    let at = move || bank.word(|w| &w.at).replace("{a}", &(desk.run.with(|r| r.current) + 1).to_string()).replace("{b}", &desk.total().to_string());
    view! {
        <div class="flex items-center justify-between gap-2 whitespace-nowrap">
            <button
                class="btn h-10"
                class=("bg-recap", move || flagged.get())
                aria-pressed=move || flagged.get().to_string()
                on:click=move |_| desk.run.update(|r| r.flags[r.current] = !r.flags[r.current])
            ><Icon d=FLAG />{bank.word(|w| &w.flag)}</button>
            <span class="text-mute tabular-nums max-lg:hidden">{at}</span>
            <button class="btn h-10 lg:hidden" aria-label=bank.word(|w| &w.sheet) on:click=move |_| desk.open.set(true)>
                <Icon d=GRID /><span class="max-[479px]:hidden">{bank.word(|w| &w.sheet)}</span>
                <span class="text-mute tabular-nums">{move || format!("{}/{}", desk.run.with(|r| r.current) + 1, desk.total())}</span>
            </button>
            <div class="flex gap-2">
                <button class="btn h-10" aria-label=bank.word(|w| &w.previous) disabled=move || desk.neighbor(false).is_none() on:click=move |_| desk.step(false)>
                    <Icon d=LEFT_ARROW /><span class="max-lg:hidden">{bank.word(|w| &w.previous)}</span>
                </button>
                <button class="btn-on h-10" aria-label=bank.word(|w| &w.next) disabled=move || desk.neighbor(true).is_none() on:click=move |_| desk.step(true)>
                    <span class="max-[389px]:hidden">{bank.word(|w| &w.next)}</span><Icon d=RIGHT_ARROW />
                </button>
            </div>
        </div>
    }
}

/// 답안지 제목과 색의 뜻
#[component]
fn Legend(desk: Desk) -> impl IntoView {
    let bank = desk.bank;
    let marks = [("bg-leaf", bank.word(|w| &w.picked)), ("bg-recap", bank.word(|w| &w.flag)), ("bg-card", bank.word(|w| &w.blank))];
    view! {
        <div class="border-b border-line p-3">
            <div class="flex items-center justify-between"><h2 class="text-[14px] font-bold">{bank.word(|w| &w.sheet)}</h2><Close desk=desk /></div>
            <ul class="mt-1.5 flex gap-3 text-[12px] text-mute">
                {marks.map(|(color, text)| view! { <li class="flex items-center gap-1.5"><span class=format!("size-3 rounded-[3px] border border-line {color}")></span>{text}</li> }).into_iter().collect_view()}
            </ul>
        </div>
    }
}

/// 답안지를 덮은 화면을 닫는 단추. 넓은 화면에서는 늘 보이므로 필요 없다
#[component]
fn Close(desk: Desk) -> impl IntoView {
    view! { <button class="btn h-9 lg:hidden" on:click=move |_| desk.open.set(false)>{desk.bank.word(|w| &w.close)}</button> }
}

/// 과목별 문항 칸. 번호 아래에 고른 답을 적고, 채점한 뒤에는 맞고 틀림을 적는다
#[component]
fn Cells(desk: Desk) -> impl IntoView {
    let bank = desk.bank;
    let size = desk.round.with_value(|p| p.format.per_subject);
    let subjects = desk.round.with_value(|p| p.format.subjects.clone());
    let cell = move |i: usize| {
        let here = Memo::new(move |_| desk.run.with(|r| r.current == i));
        let picked = Memo::new(move |_| desk.run.with(|r| r.answers[i]));
        let flagged = Memo::new(move |_| desk.run.with(|r| r.flags[i]));
        let done = Memo::new(move |_| desk.done());
        // 칸의 색, 번호 아래의 글자, 읽어 줄 말
        let state = Memo::new(move |_| {
            if done.get() {
                let (sign, color, text) = desk.mark(i);
                return (sign.to_string(), color, text);
            }
            let (sign, color, text) = match picked.get() {
                Some(n) => (n.to_string(), "bg-leaf", bank.word(|w| &w.choice).replace("{c}", &n.to_string())),
                None => ("-".to_string(), "bg-card", bank.word(|w| &w.blank)),
            };
            if flagged.get() { (sign, "bg-recap", format!("{text}, {}", bank.word(|w| &w.flag))) } else { (sign, color, text) }
        });
        view! {
            <button
                class=move || format!("grid h-11 place-content-center rounded-lg border text-center leading-tight tabular-nums {}", state.with(|s| s.1))
                class=(["border-ink", "outline", "outline-ink"], move || here.get())
                class=("border-line", move || !here.get())
                aria-label=move || format!("{}, {}", bank.numbered(|w| &w.question, i + 1), state.with(|s| s.2.clone()))
                aria-current=move || here.get().then_some("true")
                on:click=move |_| desk.go(i)
            ><span class="text-[11px]">{i + 1}</span><b class="text-[13px]">{move || state.with(|s| s.0.clone())}</b></button>
        }
    };
    view! {
        <div class="space-y-4 p-3">
            {subjects.into_iter().enumerate().map(|(s, subject)| view! {
                <section>
                    <h3 class="mb-1.5 text-[12.5px] font-bold">{bank.numbered(|w| &w.subject_at, s + 1)}" "{subject.name}</h3>
                    <div class="grid grid-cols-5 gap-1.5 sm:max-lg:grid-cols-10">{(s * size..(s + 1) * size).map(cell).collect_view()}</div>
                </section>
            }).collect_view()}
        </div>
    }
}

/// 제출하기 전에 묻는 창. 안 푼 문제가 있으면 계속 푸는 쪽을 먼저 권한다
#[component]
fn SubmitDialog(desk: Desk) -> impl IntoView {
    let bank = desk.bank;
    let blank = Memo::new(move |_| desk.run.with(|r| r.answers.len() - r.answered()));
    let flags = Memo::new(move |_| desk.run.with(|r| r.flags.iter().filter(|f| **f).count()));
    let title = move || match blank.get() {
        0 => bank.word(|w| &w.confirm),
        n => bank.numbered(|w| &w.confirm_blank, n),
    };
    let close = move |_| if let Some(dialog) = desk.asking.get_untracked() { dialog.close(); };
    view! {
        <dialog node_ref=desk.asking aria-labelledby="submit-title" class="panel m-auto w-[min(420px,calc(100vw-32px))] p-5 text-ink backdrop:bg-black/50">
            <h2 id="submit-title" class="text-[19px] font-extrabold">{title}</h2>
            <p class="mt-2 text-[14.5px] leading-[1.6] text-soft">{bank.word(|w| &w.confirm_about)}</p>
            {move || (flags.get() > 0).then(|| view! { <p class="text-[14.5px] leading-[1.6] text-soft">{bank.numbered(|w| &w.confirm_flags, flags.get())}</p> })}
            <div class="mt-5 grid grid-cols-2 gap-2.5">
                <button class="btn-on h-12 justify-center text-[15px]" on:click=close>{bank.word(|w| &w.keep)}</button>
                <button class="btn h-12 justify-center text-[15px]" on:click=move |_| desk.finish()>
                    {move || if blank.get() == 0 { bank.word(|w| &w.submit) } else { bank.word(|w| &w.submit_anyway) }}
                </button>
            </div>
        </dialog>
    }
}

/// 결과 화면에서 새로 푸는 화면으로 가는 단추. 결과는 다음에 제출할 때까지 남는다
#[component]
fn Again(desk: Desk) -> impl IntoView {
    let (here, drawn) = desk.round.with_value(|p| (p.here.clone(), p.pdf.is_none()));
    let text = if drawn { desk.bank.word(|w| &w.redraw) } else { desk.bank.word(|w| &w.retry) };
    view! { <a class="btn-on h-9 justify-center whitespace-nowrap" href=here><Icon d=REPLAY />{text}</a> }
}

/// 소수점 아래는 있을 때만 한 자리
pub fn points(n: f64) -> String {
    let text = format!("{n:.1}");
    text.strip_suffix(".0").map(str::to_string).unwrap_or(text)
}

/// 합격 여부와 과목별 점수
#[component]
fn Score(desk: Desk) -> impl IntoView {
    let bank = desk.bank;
    let report = untrack(|| desk.report());
    let score = |n: f64| bank.word(|w| &w.points).replace("{n}", &points(n));
    let (verdict, passed) = match report.verdict {
        Verdict::Pass => (bank.word(|w| &w.pass), true),
        Verdict::Low => (bank.word(|w| &w.low), false),
        Verdict::Floor => (bank.word(|w| &w.floor), false),
    };
    let time_up = desk.run.with_untracked(|r| r.left_ms <= 0.0);
    let (size, subjects) = desk.round.with_value(|p| (p.format.per_subject, p.format.subjects.clone()));
    view! {
        <div class="border-b border-line p-4">
            <div class="flex items-start gap-2">
                <h2 class="flex-1 text-[17px] font-extrabold" role="status">{verdict}</h2>
                <Close desk=desk />
            </div>
            {time_up.then(|| view! { <p class="mt-1 text-mute">{bank.word(|w| &w.time_up)}</p> })}
            <p class="mt-2 flex items-baseline justify-between text-[15px] font-bold">
                {bank.word(|w| &w.average)}<span class="rounded-md px-1.5 tabular-nums" class=("bg-done", passed) class=("bg-bad", !passed)>{score(report.average)}</span>
            </p>
            <ul class="mt-2 space-y-1">
                {subjects.into_iter().zip(report.right).zip(report.points).map(|((subject, right), n)| view! {
                    <li class="flex justify-between gap-3"><span>{subject.name}</span><span class="font-semibold whitespace-nowrap tabular-nums">{format!("{right}/{size}, {}", score(n))}</span></li>
                }).collect_view()}
            </ul>
            <div class="mt-3 space-y-2">
                <Again desk=desk />
                <button class="btn h-10 w-full justify-center" class=("bg-leaf", move || desk.only_wrong.get()) aria-pressed=move || desk.only_wrong.get().to_string() on:click=move |_| desk.only_wrong.update(|o| *o = !*o)>
                    <Icon d=Signal::derive(move || if desk.only_wrong.get() { CHECK } else { LIST }) />{bank.word(|w| &w.only_wrong)}
                </button>
            </div>
        </div>
    }
}
