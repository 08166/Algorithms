use crate::{browser::open_step, model::{Lesson, Quiz, Step, Ui}, player::Player, scene::Scene, theme};
use leptos::{ev, prelude::*};

const CARD: &str = "rounded-xl border border-line bg-card p-4";
const BTN: &str = "rounded-lg border border-ink px-3 py-2 font-bold disabled:opacity-30";
const SMALL: &str = "rounded-lg border border-line px-3 py-1 text-sm font-bold hover:border-ink";

#[component]
pub fn LessonPage(
    lesson: Lesson,
    place: String,
    next_lesson: Option<(String, String)>,
    step: Memo<usize>,
    finish: Callback<String>,
    ui: Ui,
) -> impl IntoView {
    let ui = StoredValue::new(ui);
    let t = move |pick: fn(&Ui) -> &String| ui.with_value(|u| pick(u).clone());
    let total = lesson.steps.len();
    let head = (lesson.title.clone(), lesson.subtitle.clone());
    let learn = lesson.learn.clone();
    let learn_len = learn.len();
    let metrics = lesson.metrics.clone();
    let quiz = StoredValue::new(lesson.quiz.clone());
    let id = StoredValue::new(lesson.id.clone());
    let next_lesson = StoredValue::new(next_lesson);
    let l = StoredValue::new(lesson);
    let current = move || l.with_value(|l| l.steps[step.get()].clone());
    let is_last = move || step.get() + 1 == total;

    let player = Player::new(l, step);
    Effect::new(move |_| if is_last() { finish.run(id.get_value()) });

    let go = move |i: usize| open_step(&id.get_value(), i);
    let prev = move || { let s = step.get_untracked(); if s > 0 { go(s - 1) } };
    let next = move || {
        let s = step.get_untracked();
        if s + 1 < total { go(s + 1) }
        else if let Some((id, _)) = next_lesson.get_value() { open_step(&id, 0) }
    };
    let keys = window_event_listener(ev::keydown, move |e| {
        if e.meta_key() || e.ctrl_key() || e.alt_key() { return; }
        match e.code().as_str() {
            "ArrowLeft" => prev(),
            "ArrowRight" => next(),
            "KeyR" => player.replay(),
            "KeyP" => player.toggle(),
            _ => {}
        }
    });
    on_cleanup(move || keys.remove());

    let next_label = move || {
        if !is_last() {
            return l.with_value(|l| format!("{}: {} →", t(|u| &u.next), l.steps[step.get() + 1].short));
        }
        match next_lesson.get_value() {
            Some((_, title)) => format!("{}: {title} →", t(|u| &u.next_lesson)),
            None => t(|u| &u.last),
        }
    };

    view! {
        <div class="grid gap-4 xl:grid-cols-[1fr_330px]">
            <div class="flex min-w-0 flex-col gap-4">
                <section class=CARD>
                    <p class="text-sm text-mute">{place}</p>
                    <h1 class="text-2xl font-bold">{head.0}</h1>
                    <p class="mb-3 text-mute">{head.1}</p>

                    <div class="flex flex-wrap items-start gap-2">
                        {metrics.into_iter().map(|m| view! {
                            <div class="rounded-lg border border-line px-3 py-1">
                                <div class="text-xs text-mute">{m.label}</div>
                                <div class="font-bold">
                                    {move || current().metrics.get(&m.id).cloned().unwrap_or("–".into())}
                                </div>
                            </div>
                        }).collect_view()}
                        <div class="ml-auto flex gap-2">
                            <button class=SMALL on:click=move |_| player.replay()>"↻ "{t(|u| &u.replay)}</button>
                            <button class=SMALL on:click=move |_| player.toggle()>
                                {move || if player.paused.get() { format!("▶ {}", t(|u| &u.play)) } else { format!("Ⅱ {}", t(|u| &u.pause)) }}
                            </button>
                        </div>
                    </div>

                    <Scene lesson=l step=step frame=player.frame paused=player.paused label=t(|u| &u.scene) />

                    <div class="flex h-9 overflow-hidden rounded-lg">
                        {move || current().gantt.into_iter().enumerate().map(|(i, b)| view! {
                            <div
                                class="move grid place-items-center overflow-hidden border border-stone-900 text-sm font-bold whitespace-nowrap text-stone-900"
                                style=format!("flex:{} 0 0;background:{}", b.len, theme::hex(b.color))
                                style:opacity=move || if i < player.frame.with(|f| f.bars) { "1" } else { "0" }
                            >{b.label}</div>
                        }).collect_view()}
                    </div>
                </section>

                <Timeline lesson=l step=step ui=ui on_pick=Callback::new(go) />
            </div>

            <aside class="flex flex-col gap-4">
                <div class=CARD>
                    <div aria-live="polite">
                        {move || {
                            let label = format!("{} {} / {total}", t(|u| &u.step), step.get() + 1);
                            view! { <StepText step=current() label=label ui=ui /> }
                        }}
                    </div>
                    <div class="flex gap-2">
                        <button class=BTN disabled=move || step.get() == 0 on:click=move |_| prev()>"← "{t(|u| &u.back)}</button>
                        <button
                            class=format!("{BTN} flex-1 bg-leaf")
                            disabled=move || is_last() && next_lesson.with_value(|n| n.is_none())
                            on:click=move |_| next()
                        >{next_label}</button>
                    </div>
                    <p class="mt-2 text-center text-xs text-mute">{t(|u| &u.hint)}</p>
                </div>

                <Show when=is_last>
                    {quiz.get_value().into_iter().map(|q| view! { <QuizCard quiz=q verdict=(t(|u| &u.correct), t(|u| &u.wrong)) /> }).collect_view()}
                </Show>

                <div class=CARD>
                    <h3 class="mb-2 font-bold">{t(|u| &u.learn)}</h3>
                    <ul>
                        {learn.into_iter().enumerate().map(|(i, t)| {
                            let learned = move || (step.get() + 1) * learn_len >= (i + 1) * total;
                            view! {
                                <li class="py-1 text-mute" class=("text-ink!", learned)>
                                    {move || if learned() { "☑ " } else { "☐ " }}{t}
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                </div>
            </aside>
        </div>
    }
}

/// 번호를 누르면 그 단계로 이동하는 목록
#[component]
fn Timeline(lesson: StoredValue<Lesson>, step: Memo<usize>, ui: StoredValue<Ui>, on_pick: Callback<usize>) -> impl IntoView {
    let total = lesson.with_value(|l| l.steps.len());
    let flow = ui.with_value(|u| u.flow.clone());
    let heading = flow.clone();
    view! {
        <nav class=CARD aria-label=flow>
            <div class="mb-3 flex justify-between text-sm">
                <b>{heading}</b>
                <span class="text-mute">{move || format!("{} {} / {total}", ui.with_value(|u| u.step.clone()), step.get() + 1)}</span>
            </div>
            <ol class="flex overflow-x-auto">
                {(0..total).map(|i| view! {
                    <li class="relative min-w-16 flex-1 text-center">
                        <span
                            class="absolute top-4 right-1/2 h-0.5 w-full bg-line"
                            class=("bg-mute", move || i <= step.get())
                            class:hidden=i == 0
                        ></span>
                        <button class="relative z-10" aria-current=move || (step.get() == i).then_some("step") on:click=move |_| on_pick.run(i)>
                            <span
                                class="mx-auto grid size-8 place-items-center rounded-full border bg-card text-sm font-bold"
                                class=("bg-leaf!", move || i <= step.get())
                                class=("border-ink", move || step.get() == i)
                                class=("border-line", move || step.get() != i)
                            >{i + 1}</span>
                            <span class="mt-1 block text-xs">{lesson.with_value(|l| l.steps[i].short.clone())}</span>
                        </button>
                    </li>
                }).collect_view()}
            </ol>
        </nav>
    }
}

#[component]
fn StepText(step: Step, label: String, ui: StoredValue<Ui>) -> impl IntoView {
    let kind = ui.with_value(|u| u.kind(step.kind).to_string());
    let key_label = ui.with_value(|u| u.key.clone());
    view! {
        <div class="flex justify-between text-sm font-bold">
            <span>{label}</span>
            <span class=format!("rounded-full px-3 text-stone-900 {}", theme::badge(step.kind))>{kind}</span>
        </div>
        <h2 class="my-3 text-xl font-bold">{step.title}</h2>
        {step.body.into_iter().map(|p| view! { <p class="mb-3 leading-relaxed">{p}</p> }).collect_view()}
        {step.key.map(|k| view! {
            <p class="mb-3 rounded-lg bg-tip p-3"><b>{key_label}": "</b>{k}</p>
        })}
    }
}

#[component]
fn QuizCard(quiz: Quiz, verdict: (String, String)) -> impl IntoView {
    let (picked, set_picked) = signal(None::<usize>);
    let answer = quiz.answer;
    view! {
        <div class=CARD>
            <h3 class="mb-3 font-bold">{quiz.q}</h3>
            {quiz.choices.into_iter().enumerate().map(|(i, c)| view! {
                <button
                    class="mb-2 block w-full rounded-lg border border-line px-3 py-2 text-left"
                    class=("bg-leaf", move || picked.get().is_some() && i == answer)
                    class=("bg-bad", move || picked.get() == Some(i) && i != answer)
                    disabled=move || picked.get().is_some()
                    on:click=move |_| set_picked.set(Some(i))
                >{format!("{}. {c}", i + 1)}</button>
            }).collect_view()}
            {move || picked.get().map(|p| view! {
                <p class="text-sm"><b>{if p == answer { verdict.0.clone() } else { verdict.1.clone() }}" "</b>{quiz.why.clone()}</p>
            })}
        </div>
    }
}
