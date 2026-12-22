use crate::{model::{Flow, Frame, Lesson, Node}, theme};
use leptos::{prelude::*, svg, wasm_bindgen::JsCast, web_sys::SvgsvgElement};

const CX: f64 = 46.0; // 격자 한 칸의 가로 절반
const CY: f64 = 25.0; // 격자 한 칸의 세로 절반
const H: f64 = 26.0; // 블록 높이

/// 바닥 격자 좌표를 화면 좌표로 바꾼다 (아이소메트릭 투영)
fn iso(x: f64, y: f64) -> (f64, f64) {
    ((x - y) * CX, (x + y) * CY)
}

/// 글자 폭 어림값. 한글은 영문보다 넓다
fn text_width(text: &str, size: f64) -> f64 {
    text.chars().map(|c| if c.is_ascii() { size * 0.62 } else { size }).sum()
}

fn points(list: &[(f64, f64)]) -> String {
    list.iter().map(|(x, y)| format!("{x:.1},{y:.1} ")).collect()
}

/// 블록 윗면에서 slot번째 칸의 가운데
fn spot(n: &Node, slot: f64) -> (f64, f64) {
    let (x, y) = iso(n.x + slot + 0.5, n.y + 0.5);
    (x, y - H)
}

fn center(n: &Node) -> (f64, f64) {
    spot(n, (n.w - 1.0) / 2.0)
}

/// 블록 바닥의 가운데. 선은 바닥을 따라 지나간다
fn floor(n: &Node) -> (f64, f64) {
    (n.x + n.w / 2.0, n.y + 0.5)
}

/// 바닥 격자를 따라 한 번 꺾어 가는 길: 출발, 꺾는 곳, 도착
fn route(l: &Lesson, f: &Flow) -> [(f64, f64); 3] {
    let (a, b) = (floor(find(l, &f.from)), floor(find(l, &f.to)));
    [iso(a.0, a.1), iso(b.0, a.1), iso(b.0, b.1)]
}

fn find<'a>(l: &'a Lesson, id: &str) -> &'a Node {
    l.nodes.iter().find(|n| n.id == id).expect("없는 블록 id")
}

fn block(l: StoredValue<Lesson>, step: Memo<usize>, frame: Memo<Frame>, n: Node) -> impl IntoView {
    let (a, b) = (n.x + n.w, n.y + 1.0);
    let up = |(x, y): (f64, f64)| (x, y - H);
    let (back, right, front, left) = (iso(n.x, n.y), iso(a, n.y), iso(a, b), iso(n.x, b));
    let top = points(&[up(back), up(right), up(front), up(left)]);
    let wall_l = points(&[up(left), up(front), front, left]);
    let wall_r = points(&[up(front), up(right), right, front]);
    let (cx, cy) = center(&n);
    let label_y = cy + H + n.w.max(1.0) * CY + 22.0;
    let width = text_width(&n.label, 13.0) + 20.0;
    let color = theme::hex(n.color);

    let id = n.id.clone();
    let shown = move || l.with_value(|l| l.steps[step.get()].show.contains(&id));
    let id = n.id.clone();
    let note = Memo::new(move |_| frame.with(|f| f.notes.get(&id).cloned()));

    view! {
        <g class="move" style:opacity=move || if shown() { "1" } else { "0" }>
            <g stroke="#1f1d1a" stroke-width="2" stroke-linejoin="round" fill=color>
                <polygon points=wall_l style="filter:brightness(.82)" />
                <polygon points=wall_r style="filter:brightness(.92)" />
                <polygon points=top />
            </g>
            <g transform=format!("translate({cx:.1} {label_y:.1})") text-anchor="middle">
                <rect x=-width / 2.0 y="-14" width=width height="24" rx="12" class="fill-card stroke-ink" stroke-width="1.5" />
                <text y="3" font-size="13" font-weight="700" class="fill-ink">{n.label.clone()}</text>
            </g>
            {move || note.get().map(|t| {
                let w = text_width(&t, 12.0) + 18.0;
                view! {
                    <g transform=format!("translate({cx:.1} {:.1})", cy - 48.0) text-anchor="middle">
                        <rect x=-w / 2.0 y="-15" width=w height="24" rx="6" class="fill-ink" />
                        <text y="2" font-size="12" font-weight="600" class="fill-card">{t}</text>
                    </g>
                }
            })}
        </g>
    }
}

#[component]
pub fn Scene(
    lesson: StoredValue<Lesson>,
    step: Memo<usize>,
    frame: Memo<Frame>,
    paused: ReadSignal<bool>,
    label: String,
) -> impl IntoView {
    let svg_ref = NodeRef::<svg::Svg>::new();
    Effect::new(move |_| {
        let stop = paused.get();
        if let Some(el) = svg_ref.get() {
            let el: SvgsvgElement = el.unchecked_into();
            if stop { el.pause_animations() } else { el.unpause_animations() }
        }
    });

    let grid = (-3..=9)
        .flat_map(|i| {
            let i = i as f64;
            [(iso(i, -3.0), iso(i, 9.0)), (iso(-3.0, i), iso(9.0, i))]
        })
        .map(|((x1, y1), (x2, y2))| view! { <line x1=x1 y1=y1 x2=x2 y2=y2 /> })
        .collect_view();

    // 뒤에 있는 블록부터 그려야 앞 블록이 위에 겹친다
    let mut nodes = lesson.with_value(|l| l.nodes.clone());
    nodes.sort_by(|a, b| (a.x + a.y).total_cmp(&(b.x + b.y)));
    let blocks = nodes.into_iter().map(|n| block(lesson, step, frame, n)).collect_view();

    let flows = move || {
        lesson.with_value(|l| {
            l.steps[step.get()]
                .flows
                .iter()
                .map(|f| {
                    let [p, q, r] = route(l, f);
                    let path = format!("M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}", p.0, p.1, q.0, q.1, r.0, r.1);
                    let dots = ["0s", "-1.1s"].map(|begin| {
                        view! {
                            <circle r="6" fill=theme::hex(f.color) stroke="#1f1d1a" stroke-width="1.5">
                                <animateMotion dur="2.2s" begin=begin repeatCount="indefinite" path=path.clone() />
                            </circle>
                        }
                    });
                    view! {
                        <path d=path.clone() class="stroke-ink" stroke-width="2" stroke-linejoin="round" fill="none" />
                        <g class="flow">{dots.into_iter().collect_view()}</g>
                    }
                })
                .collect_view()
        })
    };

    // 선의 이름표는 블록에 가려지지 않게 따로, 긴 구간의 가운데에 그린다
    let labels = move || {
        lesson.with_value(|l| {
            l.steps[step.get()]
                .flows
                .iter()
                .filter_map(|f| {
                    let t = f.label.clone()?;
                    let [p, q, r] = route(l, f);
                    let (a, b) = if (p.0 - q.0).abs() > (q.0 - r.0).abs() { (p, q) } else { (q, r) };
                    let w = text_width(&t, 12.0) + 18.0;
                    Some(view! {
                        <g transform=format!("translate({:.1} {:.1})", (a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0) text-anchor="middle">
                            <rect x=-w / 2.0 y="-13" width=w height="24" rx="12" class="fill-card stroke-ink" />
                            <text y="4" font-size="12" class="fill-ink">{t}</text>
                        </g>
                    })
                })
                .collect_view()
        })
    };

    let tokens = lesson
        .with_value(|l| l.tokens.clone())
        .into_iter()
        .map(|t| {
            // 처음 나타날 때 엉뚱한 곳에서 날아오지 않도록 첫 자리를 구해 둔다
            let start = lesson.with_value(|l| {
                let first = l.steps.iter().flat_map(|s| &s.frames).find_map(|f| f.at.get(&t.id));
                first.map_or((0.0, 0.0), |(n, slot)| spot(find(l, n), *slot))
            });
            let id = t.id.clone();
            let place = Memo::new(move |_| {
                lesson.with_value(|l| {
                    frame.with(|f| f.at.get(&id).map(|(n, slot)| spot(find(l, n), *slot)))
                })
            });
            // 화면에서 빠질 때는 마지막 자리에서 흐려지도록 이전 위치를 기억한다
            let last = Memo::new(move |old: Option<&(f64, f64)>| {
                place.get().or(old.copied()).unwrap_or(start)
            });
            let w = (text_width(&t.label, 13.0) + 14.0).max(34.0);
            view! {
                <g
                    class="move"
                    style:transform=move || { let (x, y) = last.get(); format!("translate({x:.1}px,{y:.1}px)") }
                    style:opacity=move || if place.get().is_some() { "1" } else { "0" }
                    text-anchor="middle"
                >
                    <rect x=-w / 2.0 y="-15" width=w height="26" rx="13" fill=theme::hex(t.color) stroke="#1f1d1a" stroke-width="2" />
                    <text y="3" font-size="13" font-weight="700" fill="#1f1d1a">{t.label}</text>
                </g>
            }
        })
        .collect_view();

    view! {
        <svg node_ref=svg_ref viewBox="-350 -105 700 400" class="w-full" role="img" aria-label=label>
            <g class="stroke-line" stroke-opacity="0.6">{grid}</g>
            {flows}
            {blocks}
            {labels}
            {tokens}
        </svg>
    }
}
