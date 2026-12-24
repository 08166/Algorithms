use crate::{browser::{is_typing, open_step}, icon::*, model::{Frame, Lesson, Quiz, Step, Ui}, player::Player, scene::Scene, theme};
use leptos::{ev, prelude::*};

/// 레슨이 코스에서 놓인 곳
#[derive(Clone, Default)]
pub struct Place {
    pub course: String,
    pub icon: &'static str,
    /// "레슨 6 / 14"
    pub at: String,
}

#[component]
pub fn LessonPage(
    lesson: Lesson,
    place: Place,
    next_lesson: Option<(String, String)>,
    step: Memo<usize>,
    finish: Callback<String>,
    ui: Ui,
) -> impl IntoView {
    let ui = StoredValue::new(ui);
    let t = move |pick: fn(&Ui) -> &String| ui.with_value(|u| pick(u).clone());
    let total = lesson.steps.len();
    let title = lesson.title.clone();
    let head = view! { <Head title=lesson.title.clone() term=lesson.term.clone() subtitle=lesson.subtitle.clone() place=place.clone() root=ui.with_value(|u| u.learn_tab.clone()) /> };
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

    let next_label = move || if is_last() && next_lesson.with_value(Option::is_some) { t(|u| &u.next_lesson) } else { t(|u| &u.next) };
    let next_title = move || match (is_last(), next_lesson.get_value()) {
        (false, _) => l.with_value(|l| l.steps[step.get() + 1].short.clone()),
        (true, Some((_, title))) => title,
        (true, None) => t(|u| &u.last),
    };
    let toggle_label = move || if player.paused.get() { t(|u| &u.play) } else { t(|u| &u.pause) };
    let minutes = t(|u| &u.minutes).replace("{n}", &total.to_string());

    view! {
        <main class="flex min-w-0 flex-col">
            {head}
            <Metrics lesson=l step=step frame=player.frame />
            <section class="relative flex min-h-0 flex-1 flex-col">
                <div class="min-h-0 flex-1 max-xl:-mx-4 max-xl:aspect-[6/5] md:max-xl:aspect-[7/4]">
                    <Scene lesson=l step=step frame=player.frame paused=player.paused label=t(|u| &u.scene) />
                </div>
                <div class="z-10 flex items-end gap-3 pt-1 xl:px-1">
                    <div class="flex shrink-0 gap-1.5" title=t(|u| &u.hint)>
                        <button class="btn size-[34px] justify-center rounded-full px-0!" title=t(|u| &u.replay) aria-label=t(|u| &u.replay) on:click=move |_| player.replay()><Icon d=REPLAY /></button>
                        <button class="btn size-[34px] justify-center rounded-full px-0!" title=toggle_label aria-label=toggle_label on:click=move |_| player.toggle()>
                            <Icon d=Signal::derive(move || if player.paused.get() { PLAY } else { PAUSE }) />
                        </button>
                    </div>
                    <div class="flex min-h-[34px] min-w-0 flex-1 items-center">
                        {move || {
                            let bars = current().gantt;
                            if bars.is_empty() { return view! { <Legend lesson=l step=step /> }.into_any(); }
                            bars.into_iter().enumerate().map(|(i, b)| view! {
                                <div class="move min-w-0" style=format!("flex:{} 0 0", b.len) style:opacity=move || if i < player.frame.with(|f| f.bars) { "1" } else { "0" }>
                                    <BarCell label=b.label color=theme::hex(b.color) />
                                </div>
                            }).collect_view().into_any()
                        }}
                    </div>
                </div>
            </section>
        </main>

        <aside class="flex min-h-0 flex-col gap-4">
            <section class="panel flex min-h-0 flex-col px-[18px] pt-4 pb-2 xl:flex-1">
                <div class="-mr-2 min-h-0 flex-1 overflow-y-auto pr-2 [scrollbar-width:thin]" aria-live="polite">
                    {move || view! { <StepText lesson=l index=step.get() ui=ui /> }}
                    <Show when=is_last>
                        {quiz.get_value().into_iter().map(|q| view! { <QuizCard quiz=q verdict=(t(|u| &u.correct), t(|u| &u.wrong)) /> }).collect_view()}
                    </Show>
                </div>
            </section>

            <section class="panel px-[18px] pt-3.5 pb-4">
                <h3 class="cap mb-2.5 flex items-center gap-2.5">
                    <span class="text-spark"><Icon d=TARGET /></span>{t(|u| &u.learn)}
                    <span class="ml-auto text-[12.5px] font-medium text-mute">{move || format!("{}/{learn_len}", (step.get() + 1) * learn_len / total)}</span>
                </h3>
                <ul class="space-y-1.5">
                    {learn.into_iter().enumerate().map(|(i, text)| {
                        let learned = move || (step.get() + 1) * learn_len / total > i;
                        view! {
                            <li class="flex gap-2.5 text-[13.2px] leading-[19px] text-mute" class=("text-soft!", learned)>
                                <span class="mt-px grid size-4 shrink-0 place-items-center rounded-full border border-edge text-white [&_svg]:size-2.5" class=(["bg-leafy", "border-leafy!"], learned)>
                                    {move || learned().then(|| view! { <Icon d=CHECK /> })}
                                </span>
                                {text}
                            </li>
                        }
                    }).collect_view()}
                </ul>
            </section>
        </aside>

        <footer class="z-10 flex min-w-0 items-center gap-3 border-line bg-panel max-xl:fixed max-xl:inset-x-0 max-xl:bottom-0 max-xl:border-t max-xl:p-2.5 max-xl:pb-[max(10px,env(safe-area-inset-bottom))] xl:col-span-2 xl:h-16 xl:gap-5 xl:rounded-2xl xl:border xl:px-3 xl:shadow-card">
            <div class="flex min-w-0 max-w-[270px] shrink-0 items-center gap-3.5 max-xl:hidden">
                <span class="grid size-[38px] shrink-0 place-items-center rounded-[10px] bg-pale text-brick"><Icon d=LIST /></span>
                <div class="min-w-0">
                    <p class="flex items-center gap-1.5 text-[12px] leading-4 text-mute [&_svg]:size-3">{place.at}<i class="mx-0.5 size-[3px] rounded-full bg-edge"></i><Icon d=CLOCK />{minutes}</p>
                    <p class="truncate text-[15px] leading-5 font-bold tracking-[-0.02em]">{title}</p>
                </div>
            </div>
            <Stepper lesson=l step=step label=t(|u| &u.flow) on_pick=Callback::new(go) />
            <div class="flex shrink-0 gap-2 xl:gap-4">
                <button class="btn h-[38px] bg-pale/60! max-xl:w-[38px] max-xl:justify-center max-xl:px-0!" aria-label=t(|u| &u.back) disabled=move || step.get() == 0 on:click=move |_| prev()><Icon d=LEFT /><span class="max-xl:hidden">{t(|u| &u.back)}</span></button>
                <button
                    class="btn-on h-[38px] whitespace-nowrap"
                    title=next_title
                    disabled=move || is_last() && next_lesson.with_value(|n| n.is_none())
                    on:click=move |_| next()
                >
                    // 좁은 화면에서는 단계 번호가 들어갈 자리를 남긴다
                    <span class="xl:hidden">{t(|u| &u.next)}</span><span class="max-xl:hidden">{next_label}</span><Icon d=RIGHT />
                </button>
            </div>
        </footer>
    }
}

/// 레슨의 제목과 소개. 오른쪽 위에는 지금 있는 과목이 나뭇가지로 이어진다
#[component]
pub fn Head(title: String, term: String, subtitle: String, place: Place, root: String) -> impl IntoView {
    view! {
        <div class="flex items-start justify-between gap-6 max-xl:flex-col-reverse max-xl:gap-2.5 xl:px-[15px]">
            <div class="min-w-0">
                <h1 class="text-[25px] leading-[1.15] font-bold tracking-[-0.03em] text-title xl:text-[27px]">{title}<Term text=term /></h1>
                <p class="mt-2 max-w-[620px] text-[14.5px] leading-[1.5] text-soft">{subtitle}</p>
            </div>
            <div class="flex shrink-0 text-[13px] font-semibold text-brick max-xl:items-center xl:flex-col">
                <span class="flex h-[29px] items-center gap-2 self-start rounded-[9px] border border-line bg-panel px-2.5"><Icon d=BOOK />{root}</span>
                <span class="flex items-center">
                    <i class="border-edge max-xl:w-6 max-xl:border-t xl:ml-[18px] xl:h-[26px] xl:w-4 xl:-translate-y-[13px] xl:rounded-bl-lg xl:border-b xl:border-l"></i>
                    <span class="flex h-[29px] items-center gap-2 rounded-[9px] border border-edge/60 bg-leaf px-2.5 xl:mt-2.5"><span class="text-spark"><Icon d=place.icon /></span>{place.course}</span>
                </span>
            </div>
        </div>
    }
}

/// 실행 순서를 보여 주는 막대 한 칸
#[component]
pub fn BarCell(label: String, color: &'static str) -> impl IntoView {
    view! { <span class="mr-[3px] grid h-[30px] place-items-center overflow-hidden rounded-md border border-[#463830] text-[12px] font-bold whitespace-nowrap text-[#2f2621]" style:background=color>{label}</span> }
}

/// 지표. 이전 단계와 값이 달라지면 강조한다
#[component]
fn Metrics(lesson: StoredValue<Lesson>, step: Memo<usize>, frame: Memo<Frame>) -> impl IntoView {
    let value = move |i: usize, id: &str| lesson.with_value(|l| l.steps[i].metrics.get(id).cloned());
    view! {
        <div class="mt-3 flex min-w-0 flex-wrap gap-2 empty:hidden xl:px-[15px]">
            {lesson.with_value(|l| l.metrics.clone()).into_iter().map(|m| {
                let id = StoredValue::new(m.id);
                let changed = move || { let s = step.get(); s > 0 && value(s, &id.get_value()) != value(s - 1, &id.get_value()) };
                // 이 단계에 값이 없는 지표는 자리만 차지하므로 숨긴다
                let empty = move || value(step.get(), &id.get_value()).is_none();
                view! {
                    <p class:hidden=empty class="flex items-baseline gap-2 rounded-xl border border-dashed border-edge px-3 py-1" class=(["border-leafy!", "bg-pale/50"], changed)>
                        <span class="text-[12px] text-mute">{m.label}</span>
                        <b class="text-[15px] font-bold tracking-[-0.02em] text-spark">{move || { let id = id.get_value(); frame.with(|f| f.metrics.get(&id).cloned()).or_else(|| value(step.get(), &id)).unwrap_or("–".into()) }}</b>
                    </p>
                }
            }).collect_view()}
        </div>
    }
}

/// 레슨 제목 옆에 작게 붙이는 실무 이름
#[component]
pub fn Term(text: String) -> impl IntoView {
    (!text.is_empty()).then(|| view! { " "<span class="inline-block text-[0.62em] font-semibold tracking-normal text-spark">{format!("({text})")}</span> })
}

/// 제목에서 괄호로 덧붙인 원어를 뺀 용어
pub fn main_term(title: &str) -> String {
    title.split(" (").next().unwrap_or(title).to_string()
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
            <p class="flex items-baseline gap-2.5 border-b border-line py-2">
                <b class="max-w-[45%] min-w-14 shrink-0">{term.to_string()}</b>
                <span class="min-w-0 text-soft">{meaning.to_string()}</span>
            </p>
        }.into_any(),
        // 이 단계의 용어가 처음 나오는 곳만 눈에 띄게 한다
        None => match find_term(&line, &mark).filter(|_| !marked) {
            Some((a, b)) => {
                marked = true;
                view! { <p class="my-2 text-soft">{line[..a].to_string()}<b class="mark text-ink">{line[a..b].to_string()}</b>{line[b..].to_string()}</p> }.into_any()
            }
            None => view! { <p class="my-2 text-soft">{line}</p> }.into_any(),
        },
    }).collect_view()
}

/// 움직이는 점의 색이 무엇을 뜻하는지
#[component]
fn Legend(lesson: StoredValue<Lesson>, step: Memo<usize>) -> impl IntoView {
    let mut items: Vec<(&'static str, String)> = Vec::new();
    lesson.with_value(|l| {
        for f in &l.steps[step.get()].flows {
            let item = (theme::pipe(f.color), f.label.clone().unwrap_or_default());
            if !item.1.is_empty() && !items.contains(&item) { items.push(item); }
        }
    });
    view! {
        <div class="flex flex-wrap gap-x-3.5 gap-y-1 text-[12px] text-mute">
            {items.into_iter().map(|(color, label)| view! {
                <span class="flex items-center gap-1.5"><i class="h-1.5 w-4 rounded-full border border-[#463830]" style:background=color></i>{label}</span>
            }).collect_view()}
        </div>
    }
}

/// 번호를 누르면 그 단계로 이동하는 줄. 지금 단계만 이름을 함께 보여 준다
#[component]
fn Stepper(lesson: StoredValue<Lesson>, step: Memo<usize>, label: String, on_pick: Callback<usize>) -> impl IntoView {
    let steps = lesson.with_value(|l| l.steps.iter().map(|s| s.short.clone()).collect::<Vec<_>>());
    view! {
        <nav class="flex min-w-0 flex-1 justify-center gap-[3px] xl:gap-[5px]" aria-label=label>
            {steps.into_iter().enumerate().map(|(i, short)| {
                let here = move || step.get() == i;
                view! {
                    <button
                        class="flex h-[34px] min-w-0 flex-1 items-center justify-center gap-2 rounded-[10px] border border-line bg-card text-[13px] max-xl:rounded-lg font-semibold text-mute hover:border-leafy xl:max-w-[58px]"
                        class=(["bg-pale!", "text-brick!"], move || i < step.get())
                        class=(["bg-main!", "border-main!", "text-white!", "xl:max-w-none!", "xl:flex-none!", "xl:px-3.5!"], here)
                        title=short.clone()
                        aria-label=format!("{}. {short}", i + 1)
                        aria-current=move || here().then_some("step")
                        on:click=move |_| on_pick.run(i)
                    >
                        <span class=(["xl:grid", "xl:size-5", "xl:place-items-center", "xl:rounded-md", "xl:bg-white/25"], here)>{i + 1}</span>
                        <span class="hidden max-w-[150px] truncate" class=("xl:block!", here)>{short.clone()}</span>
                    </button>
                }
            }).collect_view()}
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
fn StepText(lesson: StoredValue<Lesson>, index: usize, ui: StoredValue<Ui>) -> impl IntoView {
    let (step, diff, total) = lesson.with_value(|l| (l.steps[index].clone(), changes(l, index), l.steps.len()));
    let ui = ui.get_value();
    let kind = ui.kind(step.kind).to_string();
    let count = ui.step_at.replace("{a}", &(index + 1).to_string()).replace("{b}", &total.to_string());
    let term = main_term(&step.title);
    view! {
        <div class="flex items-center justify-between">
            <span class="text-[12.5px] font-medium text-mute">{count}</span>
            <span class="badge" style=theme::badge(step.kind)>{kind}</span>
        </div>
        <h2 class="mt-3 mb-2 text-[19px] leading-[1.3] font-bold tracking-[-0.022em]">{step.title.clone()}</h2>
        <div class="mb-3.5 text-[14.5px] leading-[1.55]"><Body text=step.body mark=vec![term, step.short] /></div>
        {step.key.map(|k| view! { <KeyPoint label=ui.key text=k /> })}
        {(!diff.is_empty()).then(|| view! {
            <p class="text-[12.5px] font-semibold text-mute">{ui.changed}</p>
            <ul class="mt-1.5 mb-3 space-y-1">
                {diff.into_iter().map(|(sign, text)| view! {
                    <li class="flex gap-2.5 text-[13px] leading-[1.5] text-soft">
                        <b class="mt-0.5 grid size-4 shrink-0 place-items-center rounded-full bg-pale text-[12px] leading-none text-spark">{sign}</b>{text}
                    </li>
                }).collect_view()}
            </ul>
        })}
    }
}

/// 단계의 핵심 문장
#[component]
pub fn KeyPoint(label: String, text: String) -> impl IntoView {
    view! {
        <div class="mb-3.5 flex gap-3 rounded-xl border border-tipline bg-tip p-3">
            <span class="grid size-6 shrink-0 place-items-center rounded-lg bg-done text-[var(--color-okay)]"><Icon d=BULB /></span>
            <p class="text-[13.5px] leading-[1.55] text-soft in-[article]:text-[14.5px]"><b class="mr-1.5 text-ink">{label}"."</b>{text}</p>
        </div>
    }
}

#[component]
pub fn QuizCard(quiz: Quiz, verdict: (String, String)) -> impl IntoView {
    let (picked, set_picked) = signal(None::<usize>);
    let answer = quiz.answer;
    view! {
        <div class="mb-4 border-t border-line pt-3">
            <h3 class="mb-2.5 text-[14.5px] leading-[1.5] font-semibold">{quiz.q}</h3>
            {quiz.choices.into_iter().enumerate().map(|(i, c)| view! {
                <button
                    class="mb-1.5 block w-full rounded-[10px] border border-line bg-card px-3 py-2 text-left text-[13.5px] enabled:hover:border-leafy"
                    class=("bg-done!", move || picked.get().is_some() && i == answer)
                    class=("bg-bad!", move || picked.get() == Some(i) && i != answer)
                    disabled=move || picked.get().is_some()
                    on:click=move |_| set_picked.set(Some(i))
                >{format!("{}. {c}", i + 1)}</button>
            }).collect_view()}
            {move || picked.get().map(|p| view! {
                <p class="mt-2 text-[13.5px] leading-[1.6] text-soft"><b>{if p == answer { verdict.0.clone() } else { verdict.1.clone() }}" "</b>{quiz.why.clone()}</p>
            })}
        </div>
    }
}
