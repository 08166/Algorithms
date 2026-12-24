//! 레슨을 글로 읽는 화면. 다이어그램과 같은 JSON을 위에서 아래로 펼친다

use crate::{browser::open_step, icon::*, lesson::{main_term, Body, KeyPoint, QuizCard, Term}, model::{Lesson, Step, Ui}, theme};
use leptos::prelude::*;

fn section_id(step: usize) -> String {
    format!("part-{}", step + 1)
}

/// 첫 단계로 갈 때는 제목부터 보이게 맨 위로 간다
fn scroll_to(step: usize) {
    let id = if step == 0 { "top".into() } else { section_id(step) };
    if let Some(e) = document().get_element_by_id(&id) { e.scroll_into_view(); }
}

#[component]
pub fn ReadingPage(
    lesson: Lesson,
    place: (String, String),
    next_lesson: Option<(String, String)>,
    step: Memo<usize>,
    finish: Callback<String>,
    diagram: RwSignal<bool>,
    ui: Ui,
) -> impl IntoView {
    // 검색 결과나 목차로 단계를 고르면 그 문단으로 옮긴다
    Effect::new(move |_| scroll_to(step.get()));

    let id = StoredValue::new(lesson.id.clone());
    let show_diagram = Callback::new(move |i: usize| {
        open_step(&id.get_value(), i);
        diagram.set(true);
    });
    let contents = lesson.steps.iter().enumerate().map(|(i, s)| view! {
        <li><a
            href=format!("#/{}/{}", lesson.id, i + 1)
            class="flex gap-2 rounded-lg border border-transparent px-2 py-1 text-xs leading-[1.45] hover:bg-card"
            on:click=move |_| scroll_to(i)
        ><span class="w-4 shrink-0 text-right text-mute">{i + 1}</span>{s.title.clone()}</a></li>
    }).collect_view();
    let table = compare(&lesson, ui.compare.clone());
    let verdict = (ui.correct.clone(), ui.wrong.clone());
    let button = match &next_lesson {
        Some((_, title)) => format!("{}: {title}", ui.finish_next),
        None => ui.finish.clone(),
    };
    let on_finish = move |_| {
        finish.run(id.get_value());
        if let Some((id, _)) = &next_lesson { open_step(id, 0) }
    };

    view! {
        <main class="min-w-0 rounded-xl border-[0.5px] border-line bg-main shadow-card xl:min-h-0 xl:overflow-y-auto">
            <article id="top" class="mx-auto scroll-mt-24 max-w-[780px] px-4 py-6 lg:px-8 lg:py-9">
                <p class="text-[12.5px] font-medium text-soft">{place.0}<span class="px-2 text-mute">"/"</span>{place.1}</p>
                <h1 class="mt-1.5 text-2xl leading-tight font-extrabold lg:text-[32px]">{lesson.title}<Term text=lesson.term /></h1>
                <p class="mt-2 text-sm leading-[1.6] text-mute">{lesson.subtitle}</p>
                <div class="panel mt-5 p-4">
                    <h2 class="cap mb-1.5">{ui.learn}</h2>
                    <ul class="grid gap-x-5 sm:grid-cols-2">
                        {lesson.learn.into_iter().map(|text| view! {
                            <li class="flex gap-2 py-1 text-[13px] leading-[1.5] text-soft"><span class="pt-1 text-mute"><Icon d=CHECK /></span>{text}</li>
                        }).collect_view()}
                    </ul>
                </div>
                {lesson.steps.into_iter().enumerate().map(|(i, s)| {
                    // "개념", "정리"처럼 어느 레슨에나 있는 이름은 덧붙이지 않는다
                    let plain = [&ui.problem, &ui.idea, &ui.solution, &ui.recap].contains(&&s.short);
                    section(i, s, plain, ui.key.clone(), ui.see_diagram.clone(), show_diagram)
                }).collect_view()}
                {table}
                <h2 class="mt-10 mb-3 text-xl font-extrabold">{ui.check}</h2>
                {lesson.quiz.into_iter().map(|q| view! { <QuizCard quiz=q verdict=verdict.clone() /> }).collect_view()}
                <button class="btn-on mt-6 min-h-10 w-full justify-between py-2 text-left text-sm" on:click=on_finish>{button}<Icon d=RIGHT_ARROW /></button>
            </article>
        </main>
        <aside class="panel hidden min-h-0 overflow-y-auto p-3.5 xl:block">
            <h2 class="cap mb-2">{ui.flow}</h2>
            <ol>{contents}</ol>
        </aside>
    }
}

/// 단계 하나 = 문단 하나
fn section(i: usize, s: Step, plain: bool, key: String, see: String, show_diagram: Callback<usize>) -> impl IntoView {
    // 제목에 용어 이름이 없을 때만 제목 위에 이름을 보여 준다
    let mark = vec![main_term(&s.title), s.short.clone()];
    let name = (!plain && !s.title.to_lowercase().contains(&s.short.to_lowercase()))
        .then(|| view! { <span class="block text-[12.5px] leading-normal font-semibold text-soft">{s.short.clone()}</span> });
    view! {
        <section id=section_id(i) class="mt-9 scroll-mt-26 xl:scroll-mt-6">
            <div class="mb-2.5 flex flex-wrap items-center justify-between gap-2">
                <h2 class="flex min-w-0 items-baseline gap-2.5 text-xl leading-snug font-extrabold"><span class="text-mute">{i + 1}</span><span>{name}{s.title}</span></h2>
                <button class="btn h-[26px] text-xs" on:click=move |_| show_diagram.run(i)><Icon d=LAYERS />{see}</button>
            </div>
            <div class="mb-4 text-[15px] leading-[1.8]"><Body text=s.body mark=mark /></div>
            {(!s.gantt.is_empty()).then(|| view! {
                <div class="mb-4 flex">
                    {s.gantt.into_iter().map(|b| view! {
                        <span
                            class="grid h-8 place-items-center overflow-hidden border border-[#1d1b18] text-xs font-bold whitespace-nowrap text-[#1d1b18] first:rounded-l-lg last:rounded-r-lg"
                            style=format!("flex:{} 0 0;background:{}", b.len, theme::hex(b.color))
                        >{b.label}</span>
                    }).collect_view()}
                </div>
            })}
            {s.key.map(|k| view! { <KeyPoint label=key text=k /> })}
        </section>
    }
}

/// 단계마다 달라지는 지표를 한 표로 모은다. 견줄 줄이 둘보다 적으면 표를 만들지 않는다
fn compare(l: &Lesson, title: String) -> Option<impl IntoView + use<>> {
    let rows: Vec<&Step> = l.steps.iter().filter(|s| !s.metrics.is_empty()).collect();
    if rows.len() < 2 { return None; }
    let head = l.metrics.iter().map(|m| view! { <th class="p-2.5 text-left font-bold whitespace-nowrap">{m.label.clone()}</th> }).collect_view();
    let body = rows.into_iter().map(|s| view! {
        <tr class="border-t border-line">
            <th scope="row" class="p-2.5 text-left font-bold">{s.short.clone()}</th>
            {l.metrics.iter().map(|m| view! { <td class="p-2.5 text-soft">{s.metrics.get(&m.id).cloned().unwrap_or("–".into())}</td> }).collect_view()}
        </tr>
    }).collect_view();
    Some(view! {
        <h2 class="mt-10 mb-3 text-xl font-extrabold">{title}</h2>
        <div class="panel overflow-x-auto"><table class="w-full text-[13px]"><thead class="bg-card"><tr><th></th>{head}</tr></thead><tbody>{body}</tbody></table></div>
    })
}
