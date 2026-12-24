//! 기출문제 회차 목록과 모의고사의 두 방식. 고른 것에 따라 시험이나 랜덤 퀴즈를 연다

use crate::{browser, content::Lang, exam::{points, ExamPage, Round, RESULT}, icon::*, mock::{self, Format, PastSet, Pick, Run, Words}, model::{Course, Lesson, Page}, pdf, question::{choice_key, Bank, Question}};
use leptos::{ev, prelude::*, web_sys::js_sys::Math};

const QUIZ: &str = "quiz";
const REAL: &str = "real";

/// 두 메뉴가 함께 쓰는 것
#[derive(Clone, Copy)]
struct Shelf {
    words: StoredValue<Words>,
    format: StoredValue<Format>,
    courses: StoredValue<Vec<Course>>,
    lessons: StoredValue<Vec<Lesson>>,
}

impl Shelf {
    fn new(exam: &str, lang: Lang, courses: StoredValue<Vec<Course>>, lessons: StoredValue<Vec<Lesson>>) -> Self {
        let format = mock::load_format(exam, lang).expect("formats.json 에 없는 시험");
        Shelf { words: StoredValue::new(mock::load_words(lang)), format: StoredValue::new(format), courses, lessons }
    }

    fn bank(self, pdf: Option<String>) -> Bank {
        let titles = self.courses.with_value(|all| all.iter().flat_map(|c| &c.lessons).map(|e| (e.id.clone(), e.title.clone())).collect());
        Bank { words: self.words, pdf: StoredValue::new(pdf), lessons: StoredValue::new(titles) }
    }

    fn draw(self) -> Option<Vec<Pick>> {
        self.format.with_value(|f| self.courses.with_value(|c| self.lessons.with_value(|l| mock::draw(f, c, l, &mut Math::random))))
    }

    fn real_id(self) -> String {
        self.format.with_value(|f| format!("real-{}", f.exam))
    }
}

/// 화면의 제목과 소개. 아래에 카드가 놓인다
#[component]
fn Shell(page: Page, children: Children) -> impl IntoView {
    view! {
        <main class="min-h-0 flex-1 overflow-y-auto px-4 py-6 xl:px-7">
            <h1 class="text-[25px] leading-tight font-bold tracking-[-0.03em] text-title xl:text-[27px]">{page.title}</h1>
            <p class="mt-2 max-w-[660px] text-[14.5px] text-soft">{page.intro}</p>
            {children()}
        </main>
    }
}

/// 고를 것 하나: 아이콘, 이름, 설명, 들어가는 단추
#[component]
fn Choice(icon: &'static str, name: String, lines: AnyView, go: AnyView) -> impl IntoView {
    view! {
        <article class="panel flex min-w-0 flex-col items-start p-5">
            <span class="grid size-11 place-items-center rounded-xl bg-leaf text-spark [&_svg]:size-5"><Icon d=icon /></span>
            <h2 class="mt-4 text-[18px] font-bold tracking-[-0.02em]">{name}</h2>
            <div class="mt-1 mb-4 text-mute">{lines}</div>
            <div class="mt-auto flex flex-wrap items-center gap-2.5">{go}</div>
        </article>
    }
}

fn enter(href: String, text: String) -> AnyView {
    view! { <a class="btn-on h-10" href=href>{text}<Icon d=RIGHT_ARROW /></a> }.into_any()
}

/// 풀기 단추와, 제출한 적이 있으면 지난 결과 보기 단추. key 는 지난 결과의 정답이다
fn doors(here: &str, first: &str, run: Option<&Run>, last: Option<(&Run, &[usize])>, format: &Format, w: &Words) -> AnyView {
    // 열어 보기만 한 시험은 풀던 것으로 치지 않는다
    let run = run.filter(|r| r.answered() > 0);
    let text = match (run, last) {
        (Some(_), _) => &w.continue_,
        (None, Some(_)) => &w.retry,
        (None, None) => first,
    };
    let progress = run.map(|r| view! { <p class="w-full font-semibold">{w.resume.replace("{n}", &r.answered().to_string())}</p> });
    let last = last.map(|(r, key)| {
        let score = w.finished.replace("{n}", &points(mock::grade(key, format, &r.answers).average));
        view! { <a class="btn h-10" href=format!("{here}/{RESULT}")>{w.see_result.clone()}</a><p class="w-full text-mute">{score}</p> }
    });
    view! { {progress}{enter(here.to_string(), text.to_string())}{last} }.into_any()
}

/// 기출문제: 회차를 고르면 바로 시험을 본다
#[component]
pub fn PastPage(part: Memo<String>, exam: String, lang: Lang, page: Page, courses: StoredValue<Vec<Course>>, lessons: StoredValue<Vec<Lesson>>) -> impl IntoView {
    let shelf = Shelf::new(&exam, lang, courses, lessons);
    let sets: Vec<PastSet> = mock::load_sets(lang).into_iter().filter(|s| s.exam == exam).collect();
    let sets = StoredValue::new(sets);
    let page = StoredValue::new(page);
    move || {
        let part = part.get();
        let (id, result) = split(&part);
        let set = sets.with_value(|all| all.iter().find(|s| s.id == id).cloned());
        let format = shelf.format.get_value();
        // 풀던 것이 없으면 늘 새 시험지로 시작한다. 지난 결과는 결과 주소에서만 연다
        let run = |id: &str| if result { browser::read_result(id, &format) } else { Some(browser::read_run(id, &format).unwrap_or_else(|| Run::new(&format, vec![]))) };
        match set.and_then(|s| run(&s.id).map(|r| (s, r))) {
            Some((set, run)) => {
                let round = Round {
                    here: format!("#/past/{}", set.id), id: set.id, name: set.name, back: "#/past", format, pdf: Some(set.pdf.clone()),
                    items: set.questions.into_iter().map(Into::into).collect(),
                };
                view! { <ExamPage bank=shelf.bank(Some(set.pdf.file)) round=round run=run /> }.into_any()
            }
            None => view! { <PastList shelf=shelf sets=sets.get_value() page=page.get_value() /> }.into_any(),
        }
    }
}

/// 주소의 뒷부분을 시험과, 결과를 보는지로 나눈다
fn split(part: &str) -> (&str, bool) {
    part.split_once('/').map_or((part, false), |(id, rest)| (id, rest == RESULT))
}

#[component]
fn PastList(shelf: Shelf, sets: Vec<PastSet>, page: Page) -> impl IntoView {
    let w = shelf.words.get_value();
    let format = shelf.format.get_value();
    let rule = w.format.replace("{q}", &format.questions().to_string()).replace("{m}", &format.minutes.to_string());
    let note = if sets.is_empty() { w.none.clone() } else { w.about_past.clone() };
    let cards = sets.into_iter().map(|s| {
        let key: Vec<usize> = s.questions.iter().map(|q| q.answer).collect();
        let (run, last) = (browser::read_run(&s.id, &format), browser::read_result(&s.id, &format));
        let go = doors(&format!("#/past/{}", s.id), &w.open, run.as_ref(), last.as_ref().map(|r| (r, key.as_slice())), &format, &w);
        pdf::prepare(&s.pdf.file);
        let lines = view! {
            <p>{w.not_real.clone()}</p>
            <p>{w.source.clone()}": "<a class="underline hover:text-ink" href=s.pdf.source.url target="_blank" rel="noopener">{s.pdf.source.name}</a></p>
        }.into_any();
        view! { <Choice icon=LIST name=s.name lines=lines go=go /> }
    }).collect_view();
    view! {
        <Shell page=page>
            <p class="mt-3 font-semibold">{rule}</p>
            <p class="mt-1 text-mute">{note}</p>
            <div class="mt-5 grid gap-3 md:grid-cols-2 2xl:grid-cols-3">{cards}</div>
        </Shell>
    }
}

/// 모의고사: 랜덤 퀴즈와 실전 모의고사
#[component]
pub fn MockPage(part: Memo<String>, exam: String, lang: Lang, page: Page, courses: StoredValue<Vec<Course>>, lessons: StoredValue<Vec<Lesson>>) -> impl IntoView {
    let shelf = Shelf::new(&exam, lang, courses, lessons);
    let page = StoredValue::new(page);
    move || {
        let part = part.get();
        let (mode, result) = split(&part);
        let modes = move || view! { <Modes shelf=shelf page=page.get_value() /> }.into_any();
        match mode {
            QUIZ => view! { <Quiz shelf=shelf /> }.into_any(),
            REAL => match real(shelf, result) {
                Some((round, run)) => view! { <ExamPage bank=shelf.bank(None) round=round run=run /> }.into_any(),
                None => modes(),
            },
            _ => modes(),
        }
    }
}

/// 저장된 모의고사와 그 문제들. 레슨이 바뀌어 다시 만들 수 없으면 None
fn saved_real(shelf: Shelf, result: bool) -> Option<(Run, Vec<mock::Item>)> {
    let format = shelf.format.get_value();
    let run = if result { browser::read_result(&shelf.real_id(), &format) } else { browser::read_run(&shelf.real_id(), &format) }?;
    let items = shelf.lessons.with_value(|l| run.picks.iter().map(|p| p.item(l)).collect::<Option<Vec<_>>>())?;
    (items.len() == format.questions()).then_some((run, items))
}

/// 지난 결과를 열거나, 보던 모의고사를 이어서 열거나, 새로 뽑는다. 결과가 없거나 문제가 모자라면 None
fn real(shelf: Shelf, result: bool) -> Option<(Round, Run)> {
    let format = shelf.format.get_value();
    let (run, items) = match saved_real(shelf, result) {
        Some(saved) => saved,
        None if result => return None,
        None => {
            let picks = shelf.draw()?;
            let items = shelf.lessons.with_value(|l| picks.iter().map(|p| p.item(l)).collect::<Option<Vec<_>>>())?;
            (Run::new(&format, picks), items)
        }
    };
    let name = shelf.words.with_value(|w| w.real_title.clone());
    Some((Round { id: shelf.real_id(), name, back: "#/mock", here: format!("#/mock/{REAL}"), items, format, pdf: None }, run))
}

#[component]
fn Modes(shelf: Shelf, page: Page) -> impl IntoView {
    let w = shelf.words.get_value();
    let format = shelf.format.get_value();
    let count: usize = shelf.lessons.with_value(|all| all.iter().map(|l| l.quiz.len()).sum());
    let (saved, last) = (saved_real(shelf, false), saved_real(shelf, true));
    let enough = saved.is_some() || shelf.draw().is_some();
    let key: Vec<usize> = last.iter().flat_map(|s| s.1.iter().map(|q| q.answer)).collect();
    let go = doors(&format!("#/mock/{REAL}"), &w.real_start, saved.as_ref().map(|s| &s.0), last.as_ref().map(|s| (&s.0, key.as_slice())), &format, &w);
    let about = w.real_about.replace("{n}", &format.per_subject.to_string()).replace("{q}", &format.questions().to_string()).replace("{m}", &format.minutes.to_string());
    let real = if enough { go } else { view! { <p>{w.real_short.clone()}</p> }.into_any() };
    view! {
        <Shell page=page>
            <p class="mt-1 text-mute">{w.about_mock.replace("{n}", &count.to_string())}</p>
            <div class="mt-5 grid max-w-[980px] gap-3 md:grid-cols-2">
                <Choice icon=SHUFFLE name=w.quiz_name.clone() lines=w.quiz_about.clone().into_any() go=enter(format!("#/mock/{QUIZ}"), w.quiz_start.clone()) />
                <Choice icon=CLOCK name=w.real_name.clone() lines=about.into_any() go=real />
            </div>
        </Shell>
    }
}

/// 랜덤 퀴즈: 고르면 바로 채점한다. 한 바퀴를 다 돌면 다시 섞는다
#[component]
fn Quiz(shelf: Shelf) -> impl IntoView {
    let bank = shelf.bank(None);
    let subjects = shelf.format.with_value(|f| f.subjects.clone());
    // None 이면 전체 과목
    let subject = RwSignal::new(None::<usize>);
    let shuffled = move |subject: Option<usize>| {
        let mut deck = shelf.format.with_value(|f| shelf.courses.with_value(|c| shelf.lessons.with_value(|l| {
            f.subjects.iter().enumerate().filter(|(i, _)| subject.is_none_or(|s| s == *i))
                .flat_map(|(_, s)| mock::deck(s, c, l, &mut Math::random)).collect::<Vec<_>>()
        })));
        if subject.is_none() { mock::shuffle(&mut deck, &mut Math::random); }
        deck
    };
    let deck = RwSignal::new(shuffled(None));
    let at = RwSignal::new(0);
    let picked = RwSignal::new(None::<usize>);
    // 푼 문제 수와 맞힌 수
    let tally = RwSignal::new((0, 0));
    let item = Memo::new(move |_| deck.with(|d| d.get(at.get()).cloned()));
    let answer = move |n: usize| {
        if picked.get_untracked().is_some() { return; }
        let Some(right) = item.get_untracked().and_then(|p| shelf.lessons.with_value(|l| p.item(l))).map(|q| q.answer) else { return };
        picked.set(Some(n));
        tally.update(|t| { t.0 += 1; t.1 += usize::from(n == right); });
    };
    let next = move || {
        if at.get_untracked() + 1 < deck.with_untracked(Vec::len) {
            at.update(|i| *i += 1);
        } else {
            deck.set(shuffled(subject.get_untracked()));
            at.set(0);
        }
        picked.set(None);
        window().scroll_to_with_x_and_y(0.0, 0.0);
    };
    let choose = move |s: Option<usize>| {
        subject.set(s);
        deck.set(shuffled(s));
        at.set(0);
        picked.set(None);
    };
    let keys = window_event_listener(ev::keydown, move |e| {
        if e.meta_key() || e.ctrl_key() || e.alt_key() || browser::is_typing(false) { return; }
        match e.key().as_str() {
            "ArrowRight" => next(),
            key => if let Some(n) = choice_key(key) { answer(n) },
        }
    });
    on_cleanup(move || keys.remove());

    let filters = std::iter::once((None, bank.word(|w| &w.all)))
        .chain(subjects.into_iter().enumerate().map(|(i, s)| (Some(i), s.name)));
    view! {
        <main class="min-h-0 flex-1 overflow-y-auto p-2.5 lg:p-5">
            <div class="mx-auto max-w-[860px]">
                <div class="mb-3 flex items-center gap-2.5">
                    <a class="field px-[7px]" href="#/mock" aria-label=bank.word(|w| &w.back)><Icon d=LEFT_ARROW /></a>
                    <h1 class="min-w-0 flex-1 truncate text-[15px] font-bold">{bank.word(|w| &w.quiz_name)}</h1>
                    <span class="font-semibold tabular-nums">{move || { let (all, right) = tally.get(); bank.word(|w| &w.solved).replace("{a}", &right.to_string()).replace("{b}", &all.to_string()) }}</span>
                </div>
                <div class="mb-3 flex flex-wrap gap-1.5" role="group" aria-label=bank.word(|w| &w.subject)>
                    {filters.map(|(s, name)| view! {
                        <button class="btn h-9 text-[12.5px]" class=(["bg-leaf!", "text-brick!"], move || subject.get() == s) aria-pressed=move || (subject.get() == s).to_string() on:click=move |_| choose(s)>{name}</button>
                    }).collect_view()}
                </div>
                <article class="panel p-4 lg:p-6">
                    {move || item.get().and_then(|p| shelf.lessons.with_value(|l| p.item(l))).map(|item| view! {
                        <Question bank=bank item=item picked=picked shown=Signal::derive(move || picked.get().is_some()) pick=Callback::new(answer) />
                    })}
                </article>
                <div class="mt-3 flex justify-end max-lg:sticky max-lg:bottom-2.5">
                    <button class="btn-on h-11 px-5 text-[14px]" on:click=move |_| next()>{bank.word(|w| &w.next)}<Icon d=RIGHT_ARROW /></button>
                </div>
            </div>
        </main>
    }
}
