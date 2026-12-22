//! 레슨 내용을 다른 모양으로 모아 보여 주는 화면들

use crate::{icon::*, lesson::QuizCard, model::{Course, Lesson, Page, Ui}, theme};
use leptos::prelude::*;

/// 화면 하나: 제목 아래에 과목별로 레슨 카드가 놓인다
#[component]
pub fn Board(id: String, courses: StoredValue<Vec<Course>>, lessons: StoredValue<Vec<Lesson>>, ui: Ui) -> impl IntoView {
    let Page { name, title, intro } = match id.as_str() {
        "practice" => ui.practice.clone(),
        "textbook" => ui.textbook.clone(),
        _ => ui.cheatsheets.clone(),
    };
    let id = StoredValue::new(id);
    let ui = StoredValue::new(ui);

    let groups = courses.get_value().into_iter().filter_map(|c| {
        let cards: Vec<Lesson> = lessons.with_value(|all| {
            c.lessons.iter().filter_map(|e| all.iter().find(|l| l.id == e.id).cloned())
                .filter(|l| id.get_value() != "textbook" || l.steps.iter().any(|s| s.source.is_some()))
                .collect()
        });
        if cards.is_empty() { return None; }
        Some(view! {
            <h2 class="cap mt-6 mb-3 flex items-center gap-2">
                <svg viewBox="0 0 24 24" class="size-[18px]" fill=theme::folder(c.color) aria-hidden="true"><path d=FOLDER /></svg>
                {c.title}
            </h2>
            <div class="grid items-start gap-3 md:grid-cols-2 2xl:grid-cols-3">
                {cards.into_iter().map(|l| {
                    let href = format!("#/{}/1", l.id);
                    let name = c.lessons.iter().find(|e| e.id == l.id).map(|e| e.title.clone());
                    view! {
                        <article class="panel min-w-0 p-4">
                            <a href=href class="mb-3 flex items-center justify-between gap-2 text-[15px] font-bold hover:underline">{name}<Icon d=RIGHT_ARROW /></a>
                            {if id.get_value() == "practice" { quizzes(l, ui) } else { steps(l, id.get_value() == "textbook") }}
                        </article>
                    }
                }).collect_view()}
            </div>
        })
    }).collect_view();

    view! {
        <main class="min-h-0 flex-1 overflow-y-auto px-4 py-6 lg:px-6">
            <p class="text-[12.5px] text-mute">{name}</p>
            <h1 class="text-2xl font-extrabold lg:text-[30px]">{title}</h1>
            <p class="mt-1 max-w-[660px] text-mute">{intro}</p>
            {groups}
        </main>
    }
}

fn quizzes(l: Lesson, ui: StoredValue<Ui>) -> AnyView {
    let verdict = ui.with_value(|u| (u.correct.clone(), u.wrong.clone()));
    l.quiz.into_iter().map(|q| view! { <QuizCard quiz=q verdict=verdict.clone() /> }).collect_view().into_any()
}

/// 단계 목록. 교재 대조에서는 단계 제목과 쪽수를, 요약에서는 핵심 문장을 보여 준다
fn steps(l: Lesson, with_source: bool) -> AnyView {
    let id = l.id;
    let rows = l.steps.into_iter().enumerate().filter_map(|(i, s)| {
        let (main, sub) = if with_source { (s.title, s.source.unwrap_or_default()) } else { (s.key?, s.short) };
        Some(view! {
            <li><a href=format!("#/{id}/{}", i + 1) class="flex gap-2.5 rounded-lg px-1.5 py-1 hover:bg-leaf">
                <span class="grid size-[22px] shrink-0 place-items-center rounded-full border border-edge bg-done text-[11px] font-bold">{i + 1}</span>
                <span class="min-w-0"><span class="block">{main}</span><span class="text-[11px] text-mute">{sub}</span></span>
            </a></li>
        })
    }).collect_view();
    view! { <ol>{rows}</ol> }.into_any()
}
