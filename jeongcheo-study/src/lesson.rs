use crate::{browser::{is_typing, open_step}, icon::*, model::{Frame, Lesson, Quiz, Step, Ui}, player::Player, scene::Scene, theme};
use leptos::{ev, prelude::*};

/// 지표 카드에 차례로 쓰는 아이콘
const METRIC_ICONS: [&str; 4] = [CLOCK, LAYERS, DISK, LIST];

#[component]
pub fn LessonPage(
    lesson: Lesson,
    place: (String, String),
    next_lesson: Option<(String, String)>,
    step: Memo<usize>,
    finish: Callback<String>,
    ui: Ui,
) -> impl IntoView {
    let ui = StoredValue::new(ui);
    let t = move |pick: fn(&Ui) -> &String| ui.with_value(|u| pick(u).clone());
    let total = lesson.steps.len();
    let head = (lesson.title.clone(), lesson.term.clone(), lesson.subtitle.clone());
    let learn = lesson.learn.clone();
    let learn_len = learn.len();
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
        let code = e.code();
        if e.meta_key() || e.ctrl_key() || e.alt_key() || is_typing(code == "Space") { return; }
        match code.as_str() {
            "ArrowLeft" => prev(),
            "ArrowRight" => next(),
            "KeyR" => player.replay(),
            "Space" => { e.prevent_default(); player.toggle() }
            _ => {}
        }
    });
    on_cleanup(move || keys.remove());

    let next_label = move || {
        if !is_last() {
            return l.with_value(|l| format!("{}: {}", t(|u| &u.next), l.steps[step.get() + 1].short));
        }
        match next_lesson.get_value() {
            Some((_, title)) => format!("{}: {title}", t(|u| &u.next_lesson)),
            None => t(|u| &u.last),
        }
    };
    let toggle_label = move || if player.paused.get() { t(|u| &u.play) } else { t(|u| &u.pause) };
    let count = |text: String, n: usize| text.replace("{n}", &n.to_string());

    view! {
        <main class="flex min-w-0 flex-col gap-2.5 rounded-xl border-[0.5px] border-line bg-main p-3 shadow-card lg:p-3.5">
            <div class="px-1 lg:px-3.5">
                <p class="text-[12.5px] font-medium text-soft">{place.0}<span class="px-2 text-mute">"/"</span>{place.1}</p>
                <div class="mt-1.5 flex flex-wrap items-center justify-between gap-2">
                    <h1 class="text-2xl leading-tight font-extrabold lg:text-[30px]">{head.0}<Term text=head.1 /></h1>
                    <div class="flex flex-wrap gap-2">
                        <span class="pill bg-recap"><Icon d=CLOCK />{count(t(|u| &u.minutes), total)}</span>
                        <span class="pill bg-level"><Icon d=CHECK />{count(t(|u| &u.questions), quiz.with_value(Vec::len))}</span>
                        <span class="pill bg-idea"><Icon d=LIST />{count(t(|u| &u.steps), total)}</span>
                    </div>
                </div>
                <p class="mt-1 text-mute">{head.2}</p>
            </div>

            <section class="panel relative flex min-h-0 flex-1 flex-col overflow-hidden bg-stage! p-2.5">
                <div class="z-10 flex flex-wrap items-start justify-between gap-2 lg:flex-nowrap">
                    <Metrics lesson=l step=step frame=player.frame />
                    // 좁은 화면에서는 그림 아래 오른쪽에 아이콘만 남긴다
                    <div class="flex gap-2 max-lg:absolute max-lg:right-2.5 max-lg:bottom-2.5">
                        <button class="btn h-[33px] text-xs lg:h-[26px]" aria-label=t(|u| &u.replay) on:click=move |_| player.replay()>
                            <Icon d=REPLAY /><span class="max-lg:hidden">{t(|u| &u.replay)}</span>
                        </button>
                        <button class="btn h-[33px] text-xs lg:h-[26px]" aria-label=toggle_label on:click=move |_| player.toggle()>
                            <Icon d=Signal::derive(move || if player.paused.get() { PLAY } else { PAUSE }) /><span class="max-lg:hidden">{toggle_label}</span>
                        </button>
                    </div>
                </div>
                <div class="min-h-0 flex-1 max-xl:aspect-[4/3] md:max-xl:aspect-[7/4]">
                    <Scene lesson=l step=step frame=player.frame paused=player.paused label=t(|u| &u.scene) />
                </div>
                <div class="flex min-h-6 items-end max-lg:min-h-8" class=("max-lg:pr-24", move || current().gantt.is_empty()) class=("max-lg:mb-10", move || !current().gantt.is_empty())>
                    {move || {
                        let bars = current().gantt;
                        if bars.is_empty() { return view! { <Legend lesson=l step=step /> }.into_any(); }
                        bars.into_iter().enumerate().map(|(i, b)| view! {
                            <div
                                class="move grid h-8 place-items-center overflow-hidden border border-[#1d1b18] text-xs font-bold whitespace-nowrap text-[#1d1b18] first:rounded-l-lg last:rounded-r-lg"
                                style=format!("flex:{} 0 0;background:{}", b.len, theme::hex(b.color))
                                style:opacity=move || if i < player.frame.with(|f| f.bars) { "1" } else { "0" }
                            >{b.label}</div>
                        }).collect_view().into_any()
                    }}
                </div>
            </section>

            <Timeline lesson=l step=step ui=ui on_pick=Callback::new(go) />
        </main>

        <aside class="flex min-h-0 flex-col gap-3 max-xl:pb-16">
            <section class="panel flex min-h-0 flex-col p-3.5 xl:flex-1">
                <div class="min-h-0 flex-1 overflow-y-auto pr-1 [scrollbar-width:thin]" aria-live="polite">
                    {move || {
                        let label = format!("{} {} / {total}", t(|u| &u.step), step.get() + 1);
                        view! { <StepText lesson=l index=step.get() label=label ui=ui /> }
                    }}
                    <Show when=is_last>
                        {quiz.get_value().into_iter().map(|q| view! { <QuizCard quiz=q verdict=(t(|u| &u.correct), t(|u| &u.wrong)) /> }).collect_view()}
                    </Show>
                </div>
                <div class="flex gap-2 pt-3 max-xl:fixed max-xl:inset-x-0 max-xl:bottom-0 max-xl:z-10 max-xl:border-t max-xl:border-line max-xl:bg-paper max-xl:p-3">
                    <button class="btn h-[33px] text-[13px]" disabled=move || step.get() == 0 on:click=move |_| prev()><Icon d=LEFT_ARROW />{t(|u| &u.back)}</button>
                    <button
                        class="btn-on h-[33px] min-w-0 flex-1 justify-between text-[13px]"
                        disabled=move || is_last() && next_lesson.with_value(|n| n.is_none())
                        on:click=move |_| next()
                    ><span class="truncate">{next_label}</span><Icon d=RIGHT_ARROW /></button>
                </div>
                <p class="mt-2.5 text-center text-[10.5px] text-mute max-xl:hidden">{keycaps(&t(|u| &u.hint))}</p>
            </section>

            <section class="panel p-3.5">
                <h3 class="cap mb-1.5">{t(|u| &u.learn)}</h3>
                <ul>
                    {learn.into_iter().enumerate().map(|(i, text)| {
                        let learned = move || (step.get() + 1) * learn_len >= (i + 1) * total;
                        view! {
                            <li class="flex gap-2 py-[2.5px] text-xs leading-[1.45] text-mute" class=("text-ink!", learned)>
                                <span class="mt-0.5 grid size-3.5 shrink-0 place-items-center rounded-[3px] border border-mute bg-card" class=(["bg-[#a6d38b]!", "text-[#12240f]"], learned)>
                                    {move || learned().then(|| view! { <Icon d=CHECK /> })}
                                </span>
                                {text}
                            </li>
                        }
                    }).collect_view()}
                </ul>
            </section>
        </aside>
    }
}

/// 지표 카드. 이전 단계와 값이 달라지면 왼쪽에 초록 줄이 생긴다
#[component]
fn Metrics(lesson: StoredValue<Lesson>, step: Memo<usize>, frame: Memo<Frame>) -> impl IntoView {
    let value = move |i: usize, id: &str| lesson.with_value(|l| l.steps[i].metrics.get(id).cloned());
    view! {
        <div class="flex min-w-0 gap-[7px] overflow-x-auto max-lg:w-full lg:flex-1 [scrollbar-width:none]">
            {lesson.with_value(|l| l.metrics.clone()).into_iter().enumerate().map(|(i, m)| {
                let id = StoredValue::new(m.id);
                let changed = move || { let s = step.get(); s > 0 && value(s, &id.get_value()) != value(s - 1, &id.get_value()) };
                // 이 단계에 값이 없는 지표는 자리만 차지하므로 숨긴다
                let empty = move || value(step.get(), &id.get_value()).is_none();
                view! {
                    <div class:hidden=empty class="min-w-24 shrink-0 rounded-[9px] border-[0.5px] border-line bg-card px-2.5 pt-1 pb-1.5" class=("shadow-[inset_3px_0_0_#5aa955]", changed)>
                        <p class="flex items-center gap-1 text-[9.5px] font-bold whitespace-nowrap text-mute uppercase [&_svg]:size-3"><Icon d=METRIC_ICONS[i % METRIC_ICONS.len()] />{m.label}</p>
                        <p class="text-[15px] font-extrabold">{move || { let id = id.get_value(); frame.with(|f| f.metrics.get(&id).cloned()).or_else(|| value(step.get(), &id)).unwrap_or("–".into()) }}</p>
                    </div>
                }
            }).collect_view()}
        </div>
    }
}

/// 레슨 제목 옆에 작게 붙이는 실무 이름
#[component]
pub fn Term(text: String) -> impl IntoView {
    (!text.is_empty()).then(|| view! { " "<span class="inline-block text-[0.62em] font-bold text-soft">{format!("({text})")}</span> })
}

/// 제목에서 괄호로 덧붙인 원어를 뺀 용어
pub fn main_term(title: &str) -> String {
    title.split(" (").next().unwrap_or(title).to_string()
}

/// 안내 글에서 글쇠 이름만 글쇠 모양으로 보여 준다
fn keycaps(hint: &str) -> impl IntoView + use<> {
    const KEYS: [&str; 4] = ["←", "→", "R", "Space"];
    hint.split(' ').map(str::to_string).map(|word| {
        if KEYS.contains(&word.as_str()) {
            view! { <kbd class="mx-0.5 rounded border border-line bg-card px-1 text-[10px]">{word}</kbd> }.into_any()
        } else {
            view! { {word}" " }.into_any()
        }
    }).collect_view()
}

/// 글에 처음 나오는 용어의 자리. 단어 중간에 걸린 것은 용어로 보지 않는다
fn find_term(line: &str, terms: &[String]) -> Option<(usize, usize)> {
    let lower = line.to_lowercase();
    // 소문자로 바꾸면 길이가 달라지는 글자가 있으면 자리를 믿을 수 없다
    if lower.len() != line.len() { return None; }
    terms.iter().filter(|t| t.chars().count() > 1).find_map(|t| {
        let at = lower.find(&t.to_lowercase())?;
        let end = at + t.len();
        let edge = |c: Option<char>| !c.is_some_and(|c| c.is_ascii_alphanumeric());
        (line.is_char_boundary(at) && line.is_char_boundary(end) && edge(line[..at].chars().last()) && edge(line[end..].chars().next())).then_some((at, end))
    })
}

/// 단계의 글. "용어 :: 뜻" 꼴의 줄은 용어가 눈에 띄게 두 칸으로 나눈다
#[component]
pub fn Body(text: Vec<String>, #[prop(optional)] mark: Vec<String>) -> impl IntoView {
    let mut marked = false;
    text.into_iter().map(|line| match line.split_once(" :: ") {
        Some((term, meaning)) => view! {
            <p class="flex items-baseline gap-2.5 border-b-[0.5px] border-line py-1.5">
                <b class="max-w-[45%] min-w-14 shrink-0">{term.to_string()}</b>
                <span class="min-w-0 text-soft">{meaning.to_string()}</span>
            </p>
        }.into_any(),
        // 이 단계의 용어가 처음 나오는 곳만 눈에 띄게 한다
        None => match find_term(&line, &mark).filter(|_| !marked) {
            Some((a, b)) => {
                marked = true;
                view! { <p class="my-2.5 text-soft">{line[..a].to_string()}<b class="mark text-ink">{line[a..b].to_string()}</b>{line[b..].to_string()}</p> }.into_any()
            }
            None => view! { <p class="my-2.5 text-soft">{line}</p> }.into_any(),
        },
    }).collect_view()
}

/// 움직이는 점의 색이 무엇을 뜻하는지
#[component]
fn Legend(lesson: StoredValue<Lesson>, step: Memo<usize>) -> impl IntoView {
    let mut items: Vec<(&'static str, String)> = Vec::new();
    lesson.with_value(|l| {
        for f in &l.steps[step.get()].flows {
            let item = (theme::hex(f.color), f.label.clone().unwrap_or_default());
            if !item.1.is_empty() && !items.contains(&item) { items.push(item); }
        }
    });
    view! {
        <div class="flex flex-wrap gap-x-3.5 gap-y-1 text-[11px] text-mute">
            {items.into_iter().map(|(color, label)| view! {
                <span class="flex items-center gap-1.5"><i class="size-[9px] rounded-full border border-[#1d1b18]" style:background=color></i>{label}</span>
            }).collect_view()}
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
        <nav class="panel p-2.5 pb-2" aria-label=flow>
            <div class="mb-1 flex justify-between">
                <b class="cap">{heading}</b>
                <span class="text-[11.5px] font-semibold text-mute">{move || ui.with_value(|u| u.step_at.replace("{a}", &(step.get() + 1).to_string()).replace("{b}", &total.to_string()))}</span>
            </div>
            <ol class="flex">
                {(0..total).map(|i| view! {
                    <li class="relative min-w-0 flex-1 text-center">
                        <span
                            class="absolute top-3 right-1/2 h-px w-full bg-line"
                            class=(["h-[3px]!", "top-[11px]!", "bg-ink!"], move || i <= step.get())
                            class:hidden=i == 0
                        ></span>
                        <button
                            class="relative z-10 w-full"
                            aria-current=move || (step.get() == i).then_some("step")
                            aria-label=lesson.with_value(|l| format!("{}. {}", i + 1, l.steps[i].short))
                            on:click=move |_| on_pick.run(i)
                        >
                            <span
                                class="mx-auto mt-px grid size-[22px] place-items-center rounded-full border border-edge bg-panel text-[11.5px] font-bold"
                                class=("bg-done!", move || i < step.get())
                                class=(["bg-leaf!", "border-ink!", "scale-110", "shadow-btn"], move || step.get() == i)
                            >{i + 1}</span>
                            <span
                                class="mt-1 block min-h-[30px] px-0.5 text-[11.5px] leading-[1.3] text-mute max-lg:hidden"
                                class=(["font-bold", "text-ink!"], move || step.get() == i)
                            >{lesson.with_value(|l| l.steps[i].short.clone())}</span>
                        </button>
                    </li>
                }).collect_view()}
            </ol>
            <p class="mt-1.5 text-center text-xs font-bold lg:hidden">{move || lesson.with_value(|l| l.steps[step.get()].short.clone())}</p>
        </nav>
    }
}

/// 이전 단계와 견주어 새로 나타난 블록(+), 사라진 블록(-), 바뀐 지표(~)
fn changes(l: &Lesson, index: usize) -> Vec<(&'static str, String)> {
    let Some(before) = index.checked_sub(1).map(|i| &l.steps[i]) else { return Vec::new() };
    let now = &l.steps[index];
    let only = |a: &Step, b: &Step| {
        // 같은 이름의 블록이 자리만 옮긴 것은 달라진 것으로 보지 않는다
        let names = |s: &Step| l.nodes.iter().filter(|n| s.show.contains(&n.id)).map(|n| n.label.clone()).collect::<Vec<_>>();
        let old = names(b);
        names(a).into_iter().filter(|n| !old.contains(n)).collect::<Vec<_>>().join(", ")
    };
    let blocks = [("+", only(now, before)), ("-", only(before, now))].into_iter().filter(|(_, names)| !names.is_empty());
    let values = l.metrics.iter().filter_map(|m| {
        let (a, b) = (before.metrics.get(&m.id)?, now.metrics.get(&m.id)?);
        (a != b).then(|| ("~", format!("{}: {a} → {b}", m.label)))
    });
    blocks.chain(values).collect()
}

#[component]
fn StepText(lesson: StoredValue<Lesson>, index: usize, label: String, ui: StoredValue<Ui>) -> impl IntoView {
    let (step, diff) = lesson.with_value(|l| (l.steps[index].clone(), changes(l, index)));
    let ui = ui.get_value();
    let kind = ui.kind(step.kind).to_string();
    let term = main_term(&step.title);
    view! {
        <div class="flex items-center justify-between pb-[3px]">
            <span class="cap">{label}</span>
            <span class=format!("pill text-[10.5px]! font-extrabold! uppercase {}", theme::badge(step.kind))>{kind}</span>
        </div>
        <h2 class="mt-2 mb-2 text-[19px] leading-[1.25] font-extrabold">{step.title.clone()}</h2>
        <div class="mb-3 text-[13px] leading-[1.65]"><Body text=step.body mark=vec![term, step.short] /></div>
        {step.key.map(|k| view! { <KeyPoint label=ui.key text=k /> })}
        {(!diff.is_empty()).then(|| view! {
            <p class="cap text-[11.5px]! text-mute">{ui.changed}</p>
            <ul class="mt-1.5 mb-3">
                {diff.into_iter().map(|(sign, text)| {
                    let look = match sign { "+" => "bg-solution", "-" => "bg-problem", _ => "bg-recap" };
                    view! {
                        <li class="flex gap-[7px] py-px text-xs leading-[1.45]">
                            <b class=format!("mt-0.5 grid size-3.5 shrink-0 place-items-center rounded text-[11px] {look}")>{sign}</b>{text}
                        </li>
                    }
                }).collect_view()}
            </ul>
        })}
    }
}

/// 단계의 핵심 문장
#[component]
pub fn KeyPoint(label: String, text: String) -> impl IntoView {
    view! {
        <div class="mb-3 flex gap-2.5 rounded-[10px] border-[0.5px] border-line bg-tip p-2.5">
            <span class="grid size-6 shrink-0 place-items-center rounded-lg border border-edge bg-leaf"><Icon d=BULB /></span>
            <div>
                <p class="text-[10px] font-extrabold text-mute uppercase">{label}</p>
                <p class="text-[12.2px] leading-[1.55] text-soft in-[article]:text-[13.5px]">{text}</p>
            </div>
        </div>
    }
}

#[component]
pub fn QuizCard(quiz: Quiz, verdict: (String, String)) -> impl IntoView {
    let (picked, set_picked) = signal(None::<usize>);
    let answer = quiz.answer;
    view! {
        <div class="mb-4 border-t border-line pt-3">
            <h3 class="mb-2 text-[12.8px] leading-[1.5] font-bold">{quiz.q}</h3>
            {quiz.choices.into_iter().enumerate().map(|(i, c)| view! {
                <button
                    class="mb-1.5 block w-full rounded-lg border border-line bg-card px-2.5 py-1.5 text-left text-xs enabled:hover:border-edge"
                    class=("bg-leaf!", move || picked.get().is_some() && i == answer)
                    class=("bg-bad!", move || picked.get() == Some(i) && i != answer)
                    disabled=move || picked.get().is_some()
                    on:click=move |_| set_picked.set(Some(i))
                >{format!("{}. {c}", i + 1)}</button>
            }).collect_view()}
            {move || picked.get().map(|p| view! {
                <p class="text-xs leading-[1.6] text-soft"><b>{if p == answer { verdict.0.clone() } else { verdict.1.clone() }}" "</b>{quiz.why.clone()}</p>
            })}
        </div>
    }
}
