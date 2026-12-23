//! PDF형 보기: 원본 문제지를 그대로 놓고 아래에서 답을 고른다

use crate::{browser, exam::Desk, icon::*, mock::{Area, Body, Pdf, CHOICES}, pdf};
use leptos::{html, prelude::*};

/// 문제로 옮길 때 문제 위에 남기는 여백. 단위는 포인트
const MARGIN: f64 = 6.0;

#[derive(Clone, Copy)]
struct Sheets {
    desk: Desk,
    pdf: StoredValue<Pdf>,
    /// 단 하나를 화면 너비로 크게 보는지
    large: RwSignal<bool>,
    host: NodeRef<html::Div>,
    /// 문제로 옮기느라 스스로 맞춘 높이. 직접 민 것과 구분한다
    placed: StoredValue<i32>,
}

impl Sheets {
    /// 한 쪽을 나누어 보여 줄 영역들
    fn areas(self, large: bool) -> Vec<[f64; 4]> {
        self.pdf.with_value(|p| if large { p.columns.clone() } else { vec![[0.0, 0.0, p.size[0], p.size[1]]] })
    }

    /// 문제가 시작하는 높이. 문제지를 넣은 칸의 맨 위에서 잰다
    fn top_of(self, i: usize) -> Option<f64> {
        let host = self.host.get_untracked()?;
        let [page, x, top, ..] = self.desk.round.with_value(|r| match &r.items[i].body {
            Body::Paper { stem, .. } => Some(stem[0]),
            Body::Text { .. } => None,
        })?;
        let areas = self.areas(self.large.get_untracked());
        let at = areas.iter().position(|a| (a[0]..a[0] + a[2]).contains(&x))?;
        let sheet = host.query_selector(&format!("[data-sheet='{page}-{at}']")).ok()??;
        let from = sheet.get_bounding_client_rect().top() - host.get_bounding_client_rect().top() + f64::from(host.scroll_top());
        Some(from + (top - MARGIN - areas[at][1]) / areas[at][3] * f64::from(sheet.client_height()))
    }

    /// 지금 문제를 보여 준다. 한 쪽씩 볼 때는 이미 보이는 문제면 움직이지 않는다
    fn scroll(self, i: usize, always: bool) {
        let (Some(host), Some(top)) = (self.host.get_untracked(), self.top_of(i)) else { return };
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
        let Some(host) = self.host.get_untracked() else { return };
        if host.scroll_top() == self.placed.get_value() { return; }
        let line = f64::from(host.scroll_top()) + f64::from(host.client_height()) * 0.25;
        let run = self.desk.run;
        let count = run.with_untracked(|r| r.answers.len());
        let at = (0..count).rev().find(|&i| self.top_of(i).is_some_and(|top| top <= line)).unwrap_or(0);
        if at != run.with_untracked(|r| r.current) {
            self.placed.set_value(host.scroll_top());
            run.update(|r| r.current = at);
        }
    }
}

#[component]
pub fn PaperView(desk: Desk, pdf: Pdf) -> impl IntoView {
    let bank = desk.bank;
    let sheets = Sheets { desk, pdf: StoredValue::new(pdf), large: RwSignal::new(browser::read_large()), host: NodeRef::new(), placed: StoredValue::new(-1) };
    let ready = RwSignal::new(None);
    Effect::new(move |_| {
        sheets.large.track();
        // 바뀐 크기의 쪽들이 화면에 놓인 다음에 그린다
        let Some(host) = sheets.host.get() else { return };
        sheets.pdf.with_value(|p| pdf::draw(&host, &p.file, true, ready));
        sheets.scroll(desk.run.with_untracked(|r| r.current), true);
    });
    let current = Memo::new(move |_| desk.run.with(|r| r.current));
    Effect::new(move |before: Option<usize>| {
        let i = current.get();
        // 문제지를 밀어서 바뀐 것이면 그대로 둔다
        let pushed = sheets.host.get_untracked().is_some_and(|h| h.scroll_top() == sheets.placed.get_value()) && sheets.large.get_untracked();
        if before.is_some() && !pushed { sheets.scroll(i, false); }
        i
    });
    let pick = move |large: bool| {
        browser::write_large(large);
        sheets.large.set(large);
    };
    view! {
        <div class="flex h-full min-h-0 flex-col gap-2">
            <div class="switch self-end" role="group" aria-label=bank.word(|w| &w.zoom)>
                {[(false, bank.word(|w| &w.pages)), (true, bank.word(|w| &w.columns))].map(|(large, text)| view! {
                    <button class=("on", move || sheets.large.get() == large) aria-pressed=move || (sheets.large.get() == large).to_string() on:click=move |_| pick(large)>{text}</button>
                }).into_iter().collect_view()}
            </div>
            <div class="relative min-h-0 flex-1">
                <div
                    node_ref=sheets.host
                    class="h-full overflow-y-auto rounded-xl border-[0.5px] border-line bg-card"
                    tabindex="0" role="region" aria-label=bank.word(|w| &w.original)
                    on:scroll=move |_| sheets.follow()
                >
                    {move || pages(sheets, sheets.large.get())}
                    // 마지막 문제도 맨 위까지 올릴 수 있게 비워 둔다
                    <div class="h-[70%]" class:hidden=move || !sheets.large.get()></div>
                </div>
                <p class="pointer-events-none absolute inset-x-0 top-6 text-center" role="status">
                    {move || (ready.get() != Some(true)).then(|| {
                        let text = if ready.get().is_none() { bank.word(|w| &w.loading) } else { bank.word(|w| &w.failed) };
                        view! { <span class="pill inline-flex bg-panel">{text}</span> }
                    })}
                </p>
            </div>
            <div class="panel max-h-[42%] shrink-0 overflow-y-auto p-2.5">
                {move || { let i = current.get(); if desk.run.with(|r| r.shown(i)) { notes(desk, i) } else { bubbles(desk, i) } }}
            </div>
        </div>
    }
}

/// 문제지의 쪽들. 크게 볼 때는 단을 읽는 순서대로 세로로 잇는다
fn pages(sheets: Sheets, large: bool) -> AnyView {
    let (count, key) = sheets.pdf.with_value(|p| (p.pages, p.key));
    let areas = sheets.areas(large);
    (1..=count).flat_map(|page| areas.clone().into_iter().enumerate().map(move |(i, area)| (page, i, area))).map(|(page, i, area)| {
        let [x, y, width, height] = area;
        let [key_page, kx, ky, kw, kh] = key;
        let cover = (page as f64 == key_page && (x..x + width).contains(&kx)).then(|| {
            let style = format!(
                "left:{}%;top:{}%;width:{}%;height:{}%",
                (kx - x) / width * 100.0, (ky - y) / height * 100.0, kw / width * 100.0, kh / height * 100.0,
            );
            view! {
                <div class="absolute grid place-items-center bg-[#eeeae3] p-2 text-center font-semibold text-[#4a453e]" class:hidden=move || sheets.desk.all_shown() style=style>
                    {sheets.desk.bank.word(|w| &w.hidden_key)}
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
                <canvas class="block size-full" data-box=format!("{page},{x},{y},{width},{height}") aria-hidden="true" />
                {cover}
            </div>
        }
    }).collect_view().into_any()
}

/// 지금 문제의 보기 번호 네 개
fn bubbles(desk: Desk, i: usize) -> AnyView {
    let label = desk.bank.word(|w| &w.choice);
    let picked = Memo::new(move |_| desk.run.with(|r| r.picked(i)));
    view! {
        {move || desk.untried(i)}
        <div class="flex items-center justify-center gap-3" role="group" aria-label=desk.bank.numbered(|w| &w.question, i + 1)>
            <b class="mr-2 text-[15px] whitespace-nowrap">{desk.bank.numbered(|w| &w.question, i + 1)}</b>
            {(1..=CHOICES).map(|n| {
                let on = move || picked.get() == Some(n);
                view! {
                    <button
                        class="grid size-11 place-items-center rounded-full border text-[15px] font-bold"
                        class=(["border-ink", "bg-ink", "text-paper"], on)
                        class=(["border-edge", "bg-card", "hover:bg-leaf"], move || !on())
                        aria-label=label.replace("{c}", &n.to_string())
                        aria-pressed=move || on().to_string()
                        on:click=move |_| desk.answer(n)
                    >{n}</button>
                }
            }).collect_view()}
        </div>
    }.into_any()
}

/// 채점한 뒤 지금 문제의 보기별 해설
fn notes(desk: Desk, i: usize) -> AnyView {
    let bank = desk.bank;
    let item = desk.round.with_value(|r| r.items[i].clone());
    let Body::Paper { notes, .. } = item.body else { return ().into_any() };
    let mine = desk.run.with(|r| r.picked(i));
    let (sign, color, text) = desk.mark(i);
    let lesson = bank.lesson(&item.lesson);
    view! {
        <div class="mb-2 flex items-center gap-2"><b class="text-[15px]">{bank.numbered(|w| &w.question, i + 1)}</b><span class=format!("pill {color}")>{sign}" "{text}</span></div>
        <ol class="space-y-1.5">
            {notes.into_iter().enumerate().map(|(n, note)| {
                let (right, picked) = (n + 1 == item.answer, mine == Some(n + 1));
                let tags = [(right, bank.word(|w| &w.right_answer)), (picked, bank.word(|w| &w.your_answer))];
                view! {
                    <li class="flex gap-2 rounded-lg border p-2" class=(["border-leafy", "bg-done"], right) class=(["border-line", "bg-bad"], picked && !right) class=("border-line", !right && !picked)>
                        <b class="grid size-[22px] shrink-0 place-items-center rounded-full border border-edge bg-card text-[11px]">{n + 1}</b>
                        <p class="min-w-0 leading-[1.55]">
                            {tags.into_iter().filter(|t| t.0).map(|t| view! { <b class="mr-1.5 underline">{t.1}</b> }).collect_view()}<span lang="ko">{note}</span>
                        </p>
                    </li>
                }
            }).collect_view()}
        </ol>
        {lesson}
    }.into_any()
}

/// 보기 방식 고르기: 한 문제씩 보는 UI형과 원본 문제지를 보는 PDF형
#[component]
pub fn Layouts(desk: Desk) -> impl IntoView {
    let bank = desk.bank;
    let pick = move |paper: bool| {
        browser::write_paper(paper);
        desk.paper.set(paper);
    };
    view! {
        <div class="switch" role="group" aria-label=bank.word(|w| &w.layout)>
            {[(false, LIST, bank.word(|w| &w.layout_ui)), (true, FILE, bank.word(|w| &w.layout_pdf))].map(|(paper, icon, text)| view! {
                <button class=("on", move || desk.paper.get() == paper) aria-pressed=move || (desk.paper.get() == paper).to_string() on:click=move |_| pick(paper)>
                    <span class="max-sm:hidden"><Icon d=icon /></span>{text}
                </button>
            }).into_iter().collect_view()}
        </div>
    }
}

/// 문제의 영역 하나를 canvas가 읽을 글자로 적는다
pub fn data_box(area: &Area) -> String {
    area.map(|n| n.to_string()).join(",")
}
