use crate::{model::{Frame, Lesson, Quiz}, scene::Scene};
use leptos::{ev, prelude::*};
use std::time::Duration;

const CARD: &str = "rounded-xl border border-line bg-card p-4";
const BTN: &str = "rounded-lg border border-ink px-3 py-2 font-bold disabled:opacity-30";
const SMALL: &str = "rounded-lg border border-line px-3 py-1 text-sm font-bold hover:border-ink";
const FRAME_TIME: Duration = Duration::from_millis(1300);

fn open_step(id: &str, step: usize) {
    let _ = window().location().set_hash(&format!("/{id}/{}", step + 1));
}

#[component]
pub fn LessonPage(
    lesson: Lesson,
    place: String,
    next_lesson: Option<(String, String)>,
    step: Memo<usize>,
    finish: Callback<String>,
) -> impl IntoView {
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

    // tick 0은 이전 단계의 마지막 장면, 1부터가 이번 단계의 장면이다.
    // 다시 보기를 누르면 0부터, 단계를 넘기면 1부터 재생한다.
    let (tick, set_tick) = signal(1usize);
    let (paused, set_paused) = signal(false);
    Effect::new(move |_| { step.track(); set_tick.set(1); });
    Effect::new(move |_| {
        let count = l.with_value(|l| l.steps[step.get()].frames.len());
        if !paused.get() && tick.get() < count {
            let timer = set_timeout_with_handle(move || set_tick.update(|t| *t += 1), FRAME_TIME);
            on_cleanup(move || { if let Ok(t) = timer { t.clear() } });
        }
    });
    let frame = Memo::new(move |_| -> Frame {
        l.with_value(|l| {
            let (s, t) = (step.get(), tick.get());
            if t == 0 {
                return if s == 0 { Frame::default() } else { l.steps[s - 1].frames.last().cloned().unwrap_or_default() };
            }
            let frames = &l.steps[s].frames;
            frames[(t - 1).min(frames.len() - 1)].clone()
        })
    });
    let replay = move || { set_paused.set(false); set_tick.set(0); };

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
            "KeyR" => replay(),
            "KeyP" => set_paused.update(|p| *p = !*p),
            _ => {}
        }
    });
    on_cleanup(move || keys.remove());

    let next_label = move || {
        if !is_last() {
            return l.with_value(|l| format!("다음: {} →", l.steps[step.get() + 1].short));
        }
        next_lesson.get_value().map_or("마지막 레슨이에요".into(), |(_, t)| format!("다음 레슨: {t} →"))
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
                            <button class=SMALL on:click=move |_| replay()>"↻ 다시 보기"</button>
                            <button class=SMALL on:click=move |_| set_paused.update(|p| *p = !*p)>
                                {move || if paused.get() { "▶ 재생" } else { "Ⅱ 멈춤" }}
                            </button>
                        </div>
                    </div>

                    <Scene lesson=l step=step frame=frame paused=paused />

                    <div class="flex h-9 overflow-hidden rounded-lg">
                        {move || current().gantt.into_iter().enumerate().map(|(i, b)| view! {
                            <div
                                class="move grid place-items-center overflow-hidden border border-stone-900 text-sm font-bold whitespace-nowrap text-stone-900"
                                style=format!("flex:{} 0 0;background:{}", b.len, b.color.hex())
                                style:opacity=move || if i < frame.with(|f| f.bars) { "1" } else { "0" }
                            >{b.label}</div>
                        }).collect_view()}
                    </div>
                </section>

                <nav class=CARD aria-label="단계">
                    <div class="mb-3 flex justify-between text-sm">
                        <b>"이 레슨의 흐름"</b>
                        <span class="text-mute">{move || format!("{} / {total} 단계", step.get() + 1)}</span>
                    </div>
                    <ol class="flex overflow-x-auto">
                        {(0..total).map(|i| view! {
                            <li class="relative min-w-16 flex-1 text-center">
                                <span
                                    class="absolute top-4 right-1/2 h-0.5 w-full bg-line"
                                    class=("bg-mute", move || i <= step.get())
                                    class:hidden=i == 0
                                ></span>
                                <button class="relative z-10" aria-current=move || (step.get() == i).then_some("step") on:click=move |_| go(i)>
                                    <span
                                        class="mx-auto grid size-8 place-items-center rounded-full border bg-card text-sm font-bold"
                                        class=("bg-leaf!", move || i <= step.get())
                                        class=("border-ink", move || step.get() == i)
                                        class=("border-line", move || step.get() != i)
                                    >{i + 1}</span>
                                    <span class="mt-1 block text-xs">{l.with_value(|l| l.steps[i].short.clone())}</span>
                                </button>
                            </li>
                        }).collect_view()}
                    </ol>
                </nav>
            </div>

            <aside class="flex flex-col gap-4">
                <div class=CARD>
                    <div aria-live="polite">
                        {move || {
                            let s = current();
                            view! {
                                <div class="flex justify-between text-sm font-bold">
                                    <span>{format!("{} / {total} 단계", step.get() + 1)}</span>
                                    <span class=format!("rounded-full px-3 text-stone-900 {}", s.kind.class())>{s.kind.label()}</span>
                                </div>
                                <h2 class="my-3 text-xl font-bold">{s.title}</h2>
                                {s.body.into_iter().map(|p| view! { <p class="mb-3 leading-relaxed">{p}</p> }).collect_view()}
                                {s.key.map(|k| view! {
                                    <p class="mb-3 rounded-lg bg-tip p-3"><b>"시험 포인트 "</b>{k}</p>
                                })}
                            }
                        }}
                    </div>
                    <div class="flex gap-2">
                        <button class=BTN disabled=move || step.get() == 0 on:click=move |_| prev()>"← 이전"</button>
                        <button
                            class=format!("{BTN} flex-1 bg-leaf")
                            disabled=move || is_last() && next_lesson.with_value(|n| n.is_none())
                            on:click=move |_| next()
                        >{next_label}</button>
                    </div>
                    <p class="mt-2 text-center text-xs text-mute">"← → 단계 이동 · R 다시 보기 · P 멈춤"</p>
                </div>

                <Show when=is_last>
                    {quiz.get_value().into_iter().map(|q| view! { <QuizCard quiz=q /> }).collect_view()}
                </Show>

                <div class=CARD>
                    <h3 class="mb-2 font-bold">"이 레슨에서 배우는 것"</h3>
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

#[component]
fn QuizCard(quiz: Quiz) -> impl IntoView {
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
                <p class="text-sm"><b>{if p == answer { "정답! " } else { "아쉬워요. " }}</b>{quiz.why.clone()}</p>
            })}
        </div>
    }
}
