use crate::{model::{Flow, Frame, Lesson, Node, Uml}, theme};
use leptos::{prelude::*, svg, wasm_bindgen::JsCast, web_sys::SvgsvgElement};

const CX: f64 = 46.0; // 격자 한 칸의 가로 절반
const CY: f64 = 25.0; // 격자 한 칸의 세로 절반
const H: f64 = 34.0; // 블록 높이
const MIN_VIEW: (f64, f64) = (460.0, 250.0); // 그림에 담는 가장 작은 범위
const OUTLINE: &str = "#1d1b18";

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

/// 블록의 겉모양. 시계 방향의 육각형
fn outline(n: &Node) -> [(f64, f64); 6] {
    let up = |(x, y): (f64, f64)| (x, y - H);
    let (a, b) = (n.x + n.w, n.y + 1.0);
    let (back, right, front, left) = (iso(n.x, n.y), iso(a, n.y), iso(a, b), iso(n.x, b));
    [up(back), up(right), right, front, left, up(left)]
}

fn covers(n: &Node, p: (f64, f64)) -> bool {
    let c = outline(n);
    (0..6).all(|i| {
        let (a, b) = (c[i], c[(i + 1) % 6]);
        (b.0 - a.0) * (p.1 - a.1) >= (b.1 - a.1) * (p.0 - a.0)
    })
}

/// 두 블록을 잇는 자리. 긴 블록에는 상대와 마주 보는 곳에 붙어 선이 곧게 간다
fn anchors(from: &Node, to: &Node) -> ((f64, f64), (f64, f64)) {
    let mid = |n: &Node| n.x + n.w / 2.0;
    // 폭이 1이면 두 한계가 같은 값인데 소수 오차로 뒤집힐 수 있어 clamp 를 쓰지 않는다
    let face = |x: f64, n: &Node| x.min(n.x + n.w - 0.5).max(n.x + 0.5);
    let (a, b) = if to.w >= from.w { (mid(from), face(mid(from), to)) } else { (face(mid(to), from), mid(to)) };
    ((a, from.y + 0.5), (b, to.y + 0.5))
}

/// 선 끝에 붙일 모양
fn line_end(uml: Option<Uml>) -> Option<&'static str> {
    match uml {
        None => Some("url(#arrow)"),
        Some(Uml::Association) => None,
        Some(Uml::Directed | Uml::Dependency) => Some("url(#open)"),
        Some(Uml::Generalization | Uml::Realization) => Some("url(#triangle)"),
        Some(Uml::Aggregation) => Some("url(#diamond)"),
        Some(Uml::Composition) => Some("url(#filled)"),
    }
}

/// 바닥 격자를 따라 한 번 꺾어 가는 길: 출발, 꺾는 곳, 도착.
/// 양 끝은 블록의 테두리에 닿고, 두 방향 중 블록에 덜 가려지는 쪽으로 꺾는다
fn route(l: &Lesson, show: &[String], f: &Flow) -> [(f64, f64); 3] {
    const N: usize = 120;
    let (from, to) = (find(l, &f.from), find(l, &f.to));
    let (a, b) = anchors(from, to);
    let shown: Vec<&Node> = l.nodes.iter().filter(|n| show.contains(&n.id)).collect();
    let ways = [(b.0, a.1), (a.0, b.1)].map(|bend| {
        let (p, q, r) = (iso(a.0, a.1), iso(bend.0, bend.1), iso(b.0, b.1));
        let between = |p: (f64, f64), q: (f64, f64), i: usize| {
            let t = i as f64 / N as f64;
            (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t)
        };
        let path: Vec<_> = (0..N).map(|i| between(p, q, i)).chain((0..=N).map(|i| between(q, r, i))).collect();
        let first = path.iter().position(|&p| !covers(from, p)).unwrap_or(0);
        let last = path.iter().rposition(|&p| !covers(to, p)).unwrap_or(2 * N).max(first);
        let hidden = path[first..=last].iter().filter(|&&p| shown.iter().any(|n| covers(n, p))).count();
        // 도착 직전에 앞으로 꺾이면 선이 블록 뒷면을 스치고 지나간다
        let end = path[last];
        let skims = first < N && last > N && end.1 > q.1 && (end.0 - q.0).hypot(end.1 - q.1) < 14.0;
        // 둥근 모서리에서도 틈이 없게, 시작은 블록 밑으로 조금 들어간 곳
        let first = path[..first].iter().rposition(|&p| (p.0 - path[first].0).hypot(p.1 - path[first].1) > 8.0).unwrap_or(first);
        // 꺾는 곳이 블록 안이면 남은 구간은 곧은 선이다
        let bend = if first < N && last > N { q } else { between(path[first], path[last], N / 2) };
        (hidden + usize::from(skims), [path[first], bend, end])
    });
    let [one, two] = ways;
    if two.0 < one.0 { two.1 } else { one.1 }
}

/// 꺾은선의 모서리를 둥글린 경로
fn smooth([p, q, r]: [(f64, f64); 3]) -> String {
    let near = |to: (f64, f64)| {
        let d = (to.0 - q.0).hypot(to.1 - q.1);
        let t = if d < 1.0 { 0.0 } else { (12.0 / d).min(0.5) };
        (q.0 + (to.0 - q.0) * t, q.1 + (to.1 - q.1) * t)
    };
    let (a, b) = (near(p), near(r));
    format!("M{:.1} {:.1}L{:.1} {:.1}Q{:.1} {:.1} {:.1} {:.1}L{:.1} {:.1}", p.0, p.1, a.0, a.1, q.0, q.1, b.0, b.1, r.0, r.1)
}

/// 모서리를 둥글린 다각형
fn rounded(corners: &[(f64, f64)], radius: f64) -> String {
    let n = corners.len();
    let toward = |a: (f64, f64), b: (f64, f64)| {
        let t = radius / (b.0 - a.0).hypot(b.1 - a.1);
        (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
    };
    let path: String = (0..n)
        .map(|i| {
            let c = corners[i];
            let (a, b) = (toward(c, corners[(i + n - 1) % n]), toward(c, corners[(i + 1) % n]));
            format!("{}{:.1} {:.1}Q{:.1} {:.1} {:.1} {:.1}", if i == 0 { "M" } else { "L" }, a.0, a.1, c.0, c.1, b.0, b.1)
        })
        .collect();
    path + "Z"
}

fn find<'a>(l: &'a Lesson, id: &str) -> &'a Node {
    l.nodes.iter().find(|n| n.id == id).expect("없는 블록 id")
}

/// 블록 이름. 앞면에 들어가면 면을 따라 적고, 넘치면 블록 아래 바닥에 적는다
fn name(n: &Node) -> impl IntoView + use<> {
    const SIZE: f64 = 12.5;
    let room = if n.w > 1.0 { n.w * CX } else { 2.0 * CX } - 10.0;
    let size = (SIZE * room / text_width(&n.label, SIZE)).min(SIZE);
    let inside = size >= 9.0;
    let (cx, cy) = center(n);
    let place = if inside && n.w > 1.0 {
        let (x, y) = iso(n.x + n.w / 2.0, n.y + 1.0);
        format!("matrix(1 {:.3} 0 1 {x:.1} {:.1})", CY / CX, y - H / 2.0 + 4.0)
    } else if inside {
        format!("translate({cx:.1} {:.1})", cy + CY + 13.0)
    } else {
        format!("translate({cx:.1} {:.1})", cy + H + n.w * CY + 16.0)
    };
    view! {
        <text
            transform=place
            text-anchor="middle"
            font-size=if inside { size } else { 11.5 }
            font-weight="700"
            fill=inside.then_some(OUTLINE)
            class=if inside { "" } else { "fill-ink stroke-stage" }
            stroke-width=if inside { "0" } else { "4" }
            paint-order="stroke"
        >{n.label.clone()}</text>
    }
}

fn block(l: StoredValue<Lesson>, step: Memo<usize>, n: Node) -> impl IntoView {
    let (a, b) = (n.x + n.w, n.y + 1.0);
    let up = |(x, y): (f64, f64)| (x, y - H);
    let (back, right, front, left) = (iso(n.x, n.y), iso(a, n.y), iso(a, b), iso(n.x, b));
    let shape = rounded(&outline(&n), 9.0);
    let top = points(&[up(back), up(right), up(front), up(left)]);
    let wall_l = points(&[up(left), up(front), front, left]);
    let wall_r = points(&[up(front), up(right), right, front]);
    let edges = points(&[up(left), up(front), up(right)]);
    let shadow = rounded(&[back, right, front, left].map(|(x, y)| (x, y + 7.0)), 9.0);
    let clip = format!("block-{}", n.id);

    let id = n.id.clone();
    let shown = move || l.with_value(|l| l.steps[step.get()].show.contains(&id));

    view! {
        <g class="move" style:opacity=move || if shown() { "1" } else { "0" }>
            <path d=shadow fill="#000" opacity="0.13" />
            <clipPath id=clip.clone()><path d=shape.clone() /></clipPath>
            <g clip-path=format!("url(#{clip})")>
                <path d=shape.clone() fill=theme::hex(n.color) />
                <polygon points=wall_l fill="#5a3c14" opacity="0.1" />
                <polygon points=wall_r fill="#5a3c14" opacity="0.2" />
                <polygon points=top fill="url(#shine)" />
                <polyline points=edges fill="none" stroke="#fff" stroke-opacity="0.65" stroke-width="1.5" />
                <line x1=front.0 y1=front.1 - H x2=front.0 y2=front.1 stroke="#fff" stroke-opacity="0.45" stroke-width="1.5" />
            </g>
            <path d=shape fill="none" stroke=OUTLINE stroke-width="1.8" />
            {name(&n)}
        </g>
    }
}

/// 말풍선의 가운데와 폭. 긴 블록에서는 윗면의 토큰을 가리지 않게 더 높이 띄운다
fn note_box(n: &Node, text: &str) -> (f64, f64, f64) {
    let (cx, cy) = center(n);
    let w = text_width(text, 12.0) + 18.0;
    let lift = (w / 2.0).min((n.w - 1.0) * CX / 2.0) * CY / CX;
    (cx, cy - 46.0 - lift, w)
}

/// 단계의 블록, 말풍선, 이름이 모두 들어가는 화면 범위. 단계마다 그림을 되도록 크게 보여 준다
fn frame_box(l: &Lesson, step: usize) -> String {
    let s = &l.steps[step];
    let (mut x1, mut x2, mut y1, mut y2) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    let mut fit = |x: f64, y: f64, half: f64| {
        (x1, x2) = (x1.min(x - half), x2.max(x + half));
        (y1, y2) = (y1.min(y), y2.max(y));
    };
    for n in s.show.iter().map(|id| find(l, id)) {
        let (cx, cy) = center(n);
        let (back, right, left) = (iso(n.x, n.y), iso(n.x + n.w, n.y), iso(n.x, n.y + 1.0));
        fit(back.0, back.1 - H - 6.0, 0.0);
        fit(right.0, right.1, 0.0);
        fit(left.0, left.1, 0.0);
        fit(cx, cy + H + n.w * CY + 24.0, text_width(&n.label, 11.5) / 2.0);
    }
    for (id, text) in s.frames.iter().flat_map(|f| &f.notes) {
        let (x, y, w) = note_box(find(l, id), text);
        fit(x, y - 16.0, w / 2.0);
    }
    for (x, y) in s.flows.iter().flat_map(|f| route(l, &s.show, f)) {
        fit(x, y, 6.0);
    }
    // 블록이 적은 단계가 지나치게 커지지 않게 최소 크기를 둔다
    let (w, h) = ((x2 - x1 + 24.0).max(MIN_VIEW.0), (y2 - y1 + 12.0).max(MIN_VIEW.1));
    format!("{:.0} {:.0} {w:.0} {h:.0}", (x1 + x2 - w) / 2.0, (y1 + y2 - h) / 2.0)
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

    let view_box = move || lesson.with_value(|l| frame_box(l, step.get()));
    let grid = (-20..=44)
        .flat_map(|i| {
            let i = i as f64 / 2.0;
            [(iso(i, -10.0), iso(i, 22.0)), (iso(-10.0, i), iso(22.0, i))]
        })
        .map(|((x1, y1), (x2, y2))| view! { <line x1=x1 y1=y1 x2=x2 y2=y2 /> })
        .collect_view();

    // 뒤에 있는 블록부터 그려야 앞 블록이 위에 겹친다
    let mut nodes = lesson.with_value(|l| l.nodes.clone());
    nodes.sort_by(|a, b| (a.x + a.y).total_cmp(&(b.x + b.y)));
    let blocks = nodes.into_iter().map(|n| block(lesson, step, n)).collect_view();

    let flows = move || {
        lesson.with_value(|l| {
            let s = &l.steps[step.get()];
            s.flows
                .iter()
                .map(|f| {
                    let path = smooth(route(l, &s.show, f));
                    // 표기법을 보여 주는 선에는 움직이는 점을 얹지 않는다
                    let dots = f.uml.is_none().then(|| ["0s", "-1.1s"].map(|begin| {
                        view! {
                            <circle r="4.6" fill=theme::hex(f.color) stroke=OUTLINE stroke-width="1.3">
                                <animateMotion dur="2.2s" begin=begin repeatCount="indefinite" path=path.clone() />
                            </circle>
                        }
                    }));
                    let dash = f.uml.is_some_and(Uml::dashed).then_some("7 5");
                    view! {
                        <path d=path.clone() class="stroke-ink" stroke-width="1.6" fill="none" stroke-dasharray=dash marker-end=line_end(f.uml) />
                        <g class="flow">{dots.into_iter().flatten().collect_view()}</g>
                    }
                })
                .collect_view()
        })
    };

    let notes = move || {
        lesson.with_value(|l| {
            frame.with(|f| {
                f.notes
                    .iter()
                    .map(|(id, text)| {
                        let (x, y, w) = note_box(find(l, id), text);
                        view! {
                            <g transform=format!("translate({x:.1} {y:.1})") text-anchor="middle">
                                <rect x=-w / 2.0 y="-15" width=w height="23" rx="7" class="fill-card stroke-edge" stroke-width="1.2" />
                                <text y="1" font-size="12" font-weight="600" class="fill-ink">{text.clone()}</text>
                            </g>
                        }
                    })
                    .collect_view()
            })
        })
    };

    // 선의 이름표는 블록에 가려지지 않게 따로 그린다. 같은 곳에서 갈라지는 선끼리 겹치지 않게 도착 쪽 구간이 먼저다
    let labels = move || {
        lesson.with_value(|l| {
            let s = &l.steps[step.get()];
            s.flows
                .iter()
                .filter_map(|f| {
                    let t = f.label.clone()?;
                    let [p, q, r] = route(l, &s.show, f);
                    let w = text_width(&t, 12.0) + 18.0;
                    let (first, last) = ((p.0 - q.0).abs(), (q.0 - r.0).abs());
                    let (a, b) = if last > first || last > w + 24.0 { (q, r) } else { (p, q) };
                    Some(view! {
                        <g transform=format!("translate({:.1} {:.1})", (a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0) text-anchor="middle">
                            <rect x=-w / 2.0 y="-11" width=w height="21" rx="7" class="fill-card stroke-edge" stroke-width="1.1" />
                            <text y="4" font-size="11.5" font-weight="600" class="fill-ink">{t}</text>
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
            let id = t.id.clone();
            // (자리, 보이는지, 방금 나타났는지). 사라질 때는 마지막 자리에서 흐려지고,
            // 다시 나타날 때는 미끄러져 오지 않고 새 자리에서 바로 보인다
            let place = Memo::new(move |old: Option<&((f64, f64), bool, bool)>| {
                let (last, visible, _) = old.copied().unwrap_or_default();
                let at = lesson.with_value(|l| frame.with(|f| f.at.get(&id).map(|(n, slot)| spot(find(l, n), *slot))));
                at.map_or((last, false, false), |p| (p, true, !visible))
            });
            let id = t.id.clone();
            let text = Memo::new(move |_| frame.with(|f| f.labels.get(&id).cloned()).unwrap_or_else(|| t.label.clone()));
            let w = move || text.with(|t| (text_width(t, 13.0) + 14.0).max(34.0));
            view! {
                <g
                    class="move"
                    style:transform=move || { let (x, y) = place.get().0; format!("translate({x:.1}px,{y:.1}px)") }
                    style:opacity=move || if place.get().1 { "1" } else { "0" }
                    style:transition-property=move || if place.get().2 { "opacity" } else { "" }
                    text-anchor="middle"
                >
                    <rect x=move || -w() / 2.0 y="-15" width=w height="26" rx="13" fill=theme::hex(t.color) stroke=OUTLINE stroke-width="1.6" />
                    <text y="3" font-size="12.5" font-weight="700" fill=OUTLINE>{text}</text>
                </g>
            }
        })
        .collect_view();

    view! {
        <svg node_ref=svg_ref viewBox=view_box class="size-full overflow-visible" role="img" aria-label=label>
            <defs>
                <linearGradient id="shine" x1="0" y1="0" x2="1" y2="1">
                    <stop offset="0" stop-color="#fff" stop-opacity="0.75" />
                    <stop offset="1" stop-color="#fff" stop-opacity="0.15" />
                </linearGradient>
                <radialGradient id="fade">
                    <stop offset="0.45" stop-color="#fff" />
                    <stop offset="1" stop-color="#fff" stop-opacity="0" />
                </radialGradient>
                <mask id="floor" maskUnits="userSpaceOnUse" x="-520" y="-230" width="1040" height="640">
                    <ellipse cx="0" cy="90" rx="520" ry="320" fill="url(#fade)" />
                </mask>
                <marker id="arrow" viewBox="0 0 10 10" refX="10" refY="5" markerWidth="8" markerHeight="8" orient="auto" markerUnits="userSpaceOnUse">
                    <path d="M0 0.5L10 5L0 9.5z" class="fill-ink" />
                </marker>
                <marker id="open" viewBox="0 0 12 12" refX="11" refY="6" markerWidth="14" markerHeight="14" orient="auto" markerUnits="userSpaceOnUse">
                    <path d="M1 1L11 6L1 11" class="stroke-ink" stroke-width="1.5" fill="none" />
                </marker>
                <marker id="triangle" viewBox="0 0 12 12" refX="11" refY="6" markerWidth="17" markerHeight="17" orient="auto" markerUnits="userSpaceOnUse">
                    <path d="M1 1L11 6L1 11z" class="fill-card stroke-ink" stroke-width="1.2" />
                </marker>
                <marker id="diamond" viewBox="0 0 20 12" refX="19" refY="6" markerWidth="24" markerHeight="14.4" orient="auto" markerUnits="userSpaceOnUse">
                    <path d="M1 6L10 1L19 6L10 11z" class="fill-card stroke-ink" stroke-width="1.2" />
                </marker>
                <marker id="filled" viewBox="0 0 20 12" refX="19" refY="6" markerWidth="24" markerHeight="14.4" orient="auto" markerUnits="userSpaceOnUse">
                    <path d="M1 6L10 1L19 6L10 11z" class="fill-ink stroke-ink" stroke-width="1.2" />
                </marker>
            </defs>
            <g mask="url(#floor)" class="stroke-gridline" stroke-opacity="0.55">{grid}</g>
            {flows}
            {blocks}
            {labels}
            {tokens}
            {notes}
        </svg>
    }
}

#[cfg(test)]
mod tests {
    use super::frame_box;
    use crate::content::{lessons_of, load_exams, Lang};

    /// 레슨의 좌표로 선과 화면 범위를 계산할 때 멈추지 않는지 검사한다
    #[test]
    fn every_scene_can_be_laid_out() {
        for lang in [Lang::En, Lang::Ko] {
            for l in load_exams(lang).iter().flat_map(|e| lessons_of(e, lang)) {
                for step in 0..l.steps.len() {
                    assert!(!frame_box(&l, step).contains("NaN"), "{} {step}", l.id);
                }
            }
        }
    }
}
