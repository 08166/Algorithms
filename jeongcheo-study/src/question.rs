//! 문제 하나를 보여 주는 카드. 기출문제, 실전 모의고사, 랜덤 퀴즈가 함께 쓴다

use crate::{mock::{Area, Body, Item, Words, CHOICES}, paper::data_box, pdf};
use leptos::{html, prelude::*};

const STEM_TEXT: &str = "mb-4 text-[19px] leading-[1.55] font-bold break-keep lg:mb-5 lg:text-[23px]";
const CHOICE_TEXT: &str = "min-w-0 text-[16.5px] leading-[1.5] break-keep [overflow-wrap:anywhere] lg:text-[18px]";

/// 문제가 바뀌지 않는 동안 카드가 함께 쓰는 것
#[derive(Clone, Copy)]
pub struct Bank {
    pub words: StoredValue<Words>,
    /// 기출문제의 원본 PDF
    pub pdf: StoredValue<Option<String>>,
    /// 레슨 id와 이름
    pub lessons: StoredValue<Vec<(String, String)>>,
}

impl Bank {
    pub fn word(self, pick: fn(&Words) -> &String) -> String {
        self.words.with_value(|w| pick(w).clone())
    }

    pub fn numbered(self, pick: fn(&Words) -> &String, n: usize) -> String {
        self.word(pick).replace("{n}", &n.to_string())
    }

    /// 관련 레슨으로 가는 줄
    pub fn lesson(self, id: &str) -> Option<AnyView> {
        let title = self.lessons.with_value(|all| all.iter().find(|l| l.0 == id).map(|l| l.1.clone()))?;
        Some(view! { <p class="mt-3">{self.word(|w| &w.lesson)}": "<a class="font-bold underline" href=format!("#/{id}/1")>{title}</a></p> }.into_any())
    }
}

fn number(n: usize) -> AnyView {
    view! { <span class="grid size-6 shrink-0 place-items-center rounded-full border border-line bg-panel text-[12px] lg:size-7 lg:text-[12.5px] font-bold">{n}</span> }.into_any()
}

/// 문제와 보기 네 개. shown 이면 정답과 해설까지 보여 주고 답을 바꿀 수 없다
#[component]
pub fn Question(bank: Bank, item: Item, #[prop(into)] picked: Signal<Option<usize>>, #[prop(into)] shown: Signal<bool>, pick: Callback<usize>) -> impl IntoView {
    let Item { answer, lesson, body } = item;
    // 보기 하나: 안의 내용은 문제 종류마다 다르고, 고른 표시와 정답 표시는 같다
    let choice = move |n: usize, content: AnyView, note: Option<String>| {
        let mine = move || picked.get() == Some(n);
        let right = move || shown.get() && n == answer;
        let wrong = move || shown.get() && mine() && n != answer;
        let note = StoredValue::new(note);
        view! {
            <li
                class="rounded-xl border"
                class=(["border-leafy", "bg-leaf", "outline", "outline-leafy"], move || mine() && !shown.get())
                class=(["border-okay", "bg-done"], right)
                class=(["border-line", "bg-bad"], wrong)
                class=(["border-line", "bg-card"], move || !mine() && !right())
            >
                <button
                    class="flex min-h-13 w-full items-center gap-2.5 rounded-xl px-2.5 py-2.5 lg:gap-3.5 lg:px-3.5 text-left enabled:hover:bg-ink/5"
                    aria-pressed=move || mine().to_string()
                    disabled=move || shown.get()
                    on:click=move |_| pick.run(n)
                >{content}</button>
                {move || shown.get().then(|| {
                    let tags = [(n == answer, bank.word(|w| &w.right_answer)), (mine(), bank.word(|w| &w.your_answer))];
                    let tags: Vec<_> = tags.into_iter().filter(|t| t.0).map(|t| view! { <b class="mr-2 underline">{t.1}</b> }).collect();
                    let note = note.get_value();
                    (!tags.is_empty() || note.is_some()).then(|| view! {
                        <p class="border-t border-line px-3 py-2.5 text-[14.5px] leading-[1.65] lg:px-4 lg:text-[15px]">{tags}<span lang="ko">{note}</span></p>
                    })
                })}
            </li>
        }
    };
    let (content, why) = match body {
        Body::Text { q, choices, why } => {
            let choices = choices.into_iter().enumerate().map(|(i, text)| choice(i + 1, view! {
                {number(i + 1)}
                <span class=CHOICE_TEXT>{text}</span>
            }.into_any(), None)).collect_view();
            (view! {
                <h2 class=STEM_TEXT>{q}</h2>
                <ol class="space-y-2">{choices}</ol>
            }.into_any(), Some(why))
        }
        Body::Paper { stem, figure, breaks, choices, notes } => {
            let pictures = choices.iter().zip(&breaks[1..]).filter(|(_, b)| b.is_none()).flat_map(|(parts, _)| parts);
            let widest = figure.iter().chain(pictures).fold(1.0, |max: f64, a| max.max(a[3]));
            let items = choices.iter().zip(&breaks[1..]).zip(notes).enumerate().map(|(i, ((parts, breaks), note))| {
                let content = match breaks {
                    Some(breaks) => view! { <span class=CHOICE_TEXT>{words(parts, breaks, Some(i + 1))}</span> }.into_any(),
                    None => crops(parts),
                };
                choice(i + 1, view! { {number(i + 1)}{content} }.into_any(), Some(note))
            }).collect_view();
            let host = NodeRef::<html::Div>::new();
            let ready = RwSignal::new(None);
            Effect::new(move |_| if let Some(host) = host.get() {
                bank.pdf.with_value(|url| if let Some(url) = url { pdf::draw(&host, url, false, ready); });
            });
            (view! {
                <div node_ref=host class="sheet" style=format!("--widest:{widest}")>
                    {move || (ready.get() != Some(true)).then(|| view! {
                        <p class="mb-2 text-mute" role="status">{if ready.get().is_none() { bank.word(|w| &w.loading) } else { bank.word(|w| &w.failed) }}</p>
                    })}
                    <h2 class=STEM_TEXT>{words(&stem, breaks[0].as_deref().unwrap_or_default(), None)}</h2>
                    {(!figure.is_empty()).then(|| view! {
                        <figure class="mb-4 rounded-xl border border-line bg-card p-2 lg:p-3.5">
                            <figcaption class="mb-2 border-l-[3px] border-leafy pl-2 text-[12px] leading-none font-bold">{bank.word(|w| &w.figure)}</figcaption>
                            {crops(&figure)}
                        </figure>
                    })}
                    <ol class="space-y-2">{items}</ol>
                </div>
            }.into_any(), None)
        }
    };
    let lesson = StoredValue::new(lesson);
    let why = StoredValue::new(why);
    view! {
        {content}
        {move || shown.get().then(|| view! {
            <div class="mt-4 text-[14.5px] leading-[1.65] lg:text-[15px]">
                {why.get_value().map(|text| view! { <p class="rounded-xl bg-tip p-3"><b class="mr-2">{bank.word(|w| &w.why)}</b>{text}</p> })}
                {lesson.with_value(|id| bank.lesson(id))}
            </div>
        })}
    }
}

/// PDF에서 글자를 읽어 채울 자리. 보기면 mark 에 보기 번호를 적는다
fn words(parts: &[Area], breaks: &str, mark: Option<usize>) -> AnyView {
    let text = parts.iter().map(data_box).collect::<Vec<_>>().join(";");
    view! { <span lang="ko" data-text=text data-breaks=breaks.to_string() data-mark=mark></span> }.into_any()
}

/// PDF에서 그림으로 잘라 볼 영역들
fn crops(parts: &[Area]) -> AnyView {
    let parts = parts.iter().map(|area| view! {
        <canvas class="crop" data-box=data_box(area) style=format!("--w:{};--h:{}", area[3], area[4]) aria-hidden="true" />
    }).collect_view();
    view! { <span class="block">{parts}</span> }.into_any()
}

/// 눌린 키가 보기 번호면 그 번호
pub fn choice_key(key: &str) -> Option<usize> {
    key.parse().ok().filter(|n| (1..=CHOICES).contains(n))
}
