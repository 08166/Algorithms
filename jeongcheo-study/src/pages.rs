//! 레슨 내용을 다른 모양으로 모아 보여 주는 화면들

use crate::{icon::{self, *}, lesson::QuizCard, model::{Course, Lesson, Page, Ui}};
use leptos::prelude::*;

/// 화면 하나: 제목 아래에 과목별로 레슨 카드가 놓인다
#[component]
pub fn Board(id: String, courses: StoredValue<Vec<Course>>, lessons: StoredValue<Vec<Lesson>>, ui: Ui) -> impl IntoView {
    let Page { name, title, intro } = match id.as_str() {
        "practice" => ui.practice.clone(),
        _ => ui.cheatsheets.clone(),
    };
    let id = StoredValue::new(id);
    let ui = StoredValue::new(ui);

    let groups = courses.get_value().into_iter().filter_map(|c| {
        let cards: Vec<Lesson> = lessons.with_value(|all| {
            c.lessons.iter().filter_map(|e| all.iter().find(|l| l.id == e.id).cloned()).collect()
        });
        if cards.is_empty() { return None; }
        Some(view! {
            <h2 class="cap mt-8 mb-3 flex items-center gap-2.5">
                <span class="grid size-8 place-items-center rounded-[10px] bg-pale text-spark"><Icon d=icon::course(&c.icon) /></span>
                {c.title}
            </h2>
            <div class="grid items-start gap-4 md:grid-cols-2 2xl:grid-cols-3">
                {cards.into_iter().map(|l| {
                    let href = format!("#/{}/1", l.id);
                    let name = c.lessons.iter().find(|e| e.id == l.id).map(|e| e.title.clone());
                    view! {
                        <article class="panel min-w-0 p-4">
                            <a href=href class="mb-3 flex items-center justify-between gap-2 text-[16px] font-bold tracking-[-0.02em] hover:text-spark">{name}<Icon d=RIGHT_ARROW /></a>
                            {if id.get_value() == "practice" { quizzes(l, ui) } else { steps(l) }}
                        </article>
                    }
                }).collect_view()}
            </div>
        })
    }).collect_view();

    view! {
        <main class="min-h-0 flex-1 overflow-y-auto px-4 py-6 xl:px-7">
            <p class="text-[13px] font-semibold text-spark">{name}</p>
            <h1 class="mt-1 text-[25px] leading-tight font-bold tracking-[-0.03em] text-title xl:text-[27px]">{title}</h1>
            <p class="mt-2 max-w-[660px] text-[14.5px] text-soft">{intro}</p>
            {groups}
        </main>
    }
}

fn quizzes(l: Lesson, ui: StoredValue<Ui>) -> AnyView {
    let verdict = ui.with_value(|u| (u.correct.clone(), u.wrong.clone()));
    l.quiz.into_iter().map(|q| view! { <QuizCard quiz=q verdict=verdict.clone() /> }).collect_view().into_any()
}

/// 단계마다 핵심 문장 하나
fn steps(l: Lesson) -> AnyView {
    let id = l.id;
    let rows = l.steps.into_iter().enumerate().filter_map(|(i, s)| {
        let main = s.key?;
        Some(view! {
            <li><a href=format!("#/{id}/{}", i + 1) class="flex gap-2.5 rounded-lg px-1.5 py-1 hover:bg-pale/50">
                <span class="grid size-6 shrink-0 place-items-center rounded-lg bg-pale text-[12px] font-semibold text-brick">{i + 1}</span>
                <span class="min-w-0"><span class="block">{main}</span><span class="text-[12.5px] text-mute">{s.short}</span></span>
            </a></li>
        })
    }).collect_view();
    view! { <ol>{rows}</ol> }.into_any()
}
