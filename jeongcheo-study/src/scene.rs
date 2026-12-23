use crate::{browser, icon, model::{Flow, Frame, Lesson, Node, Shape, Step, Uml, Zone}, theme};
use leptos::{prelude::*, svg, wasm_bindgen::JsCast, web_sys::{SvgAnimationElement, SvgsvgElement}};

const CX: f64 = 56.0; // 격자 한 칸의 가로 절반
const CY: f64 = 28.0; // 격자 한 칸의 세로 절반
const H: f64 = 46.0; // 블록 높이
const VIEW: (f64, f64) = (720.0, 440.0); // 그림에 담는 범위. 단계가 바뀌어도 블록의 크기가 같게 보인다
const SMALL_VIEW: (f64, f64) = (500.0, 340.0); // 휴대폰에서는 글자가 읽히게 더 가까이 본다
const GAP: f64 = 9.0; // 화살표가 블록 앞에서 멈추는 거리
const PILE: f64 = 23.0; // 폭 1인 블록에 쌓은 토큰의 간격
const NAME: f64 = 13.0; // 블록 이름의 글자 크기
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

/// 이 단계에서 폭 1인 블록에 놓이는 칸들. 앞에 있을수록 아래에 쌓는다.
/// 오래 머무는 토큰이 아래로 가야 위의 토큰이 떠난 뒤에 공중에 남지 않는다
fn pile(s: &Step, id: &str) -> Vec<f64> {
    let mut seats: Vec<(f64, usize, usize)> = Vec::new(); // (칸, 처음 장면, 마지막 장면)
    for (i, f) in s.frames.iter().enumerate() {
        for (_, slot) in f.at.values().filter(|(at, _)| at == id) {
            match seats.iter_mut().find(|t| t.0 == *slot) {
                Some(t) => t.2 = i,
                None => seats.push((*slot, i, i)),
            }
        }
    }
    seats.sort_by(|a, b| b.2.cmp(&a.2).then(a.1.cmp(&b.1)).then(a.0.total_cmp(&b.0)));
    seats.into_iter().map(|t| t.0).collect()
}

/// 토큰의 자리. 긴 블록에서는 칸을 따라 놓고, 폭 1인 블록에서는 이름을 가리지 않게 위로 쌓는다
fn seat(s: &Step, n: &Node, slot: f64, width: f64) -> (f64, f64) {
    if n.w > 1.0 {
        // 글자가 긴 토큰은 양 끝 모서리 밖으로 나가지 않게 안쪽으로 당긴다
        let inset = ((width - 48.0) / 2.0 / CX).clamp(0.0, (n.w - 1.0) / 2.0);
        return spot(n, slot.max(inset).min(n.w - 1.0 - inset));
    }
    let level = pile(s, &n.id).iter().position(|&t| t == slot).unwrap_or(0);
    let (x, y) = center(n);
    (x, y - headroom(n) - level as f64 * PILE)
}

fn center(n: &Node) -> (f64, f64) {
    spot(n, (n.w - 1.0) / 2.0)
}

fn is_human(n: &Node) -> bool {
    matches!(n.shape, Some(Shape::Person | Shape::People))
}

/// 블록의 높이. 사람은 얇은 판 위에 선다
fn height(n: &Node) -> f64 {
    if is_human(n) { 14.0 } else { H }
}

/// 윗면에서 첫 토큰까지의 높이. 사람은 몸을 가리지 않게 머리 위에 둔다
fn headroom(n: &Node) -> f64 {
    match n.shape {
        Some(Shape::Person) => 43.0,
        Some(Shape::People) => 33.0,
        _ => 0.0,
    }
}

/// 블록의 겉모양. 시계 방향의 육각형
fn outline(n: &Node) -> [(f64, f64); 6] {
    let up = |(x, y): (f64, f64)| (x, y - height(n));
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

/// 두 구간이 함께 지나는 곳의 가운데. 스치기만 하면 없는 것으로 본다
fn shared(a: (f64, f64), b: (f64, f64)) -> Option<f64> {
    let (low, high) = (a.0.max(b.0), a.1.min(b.1));
    (high - low > 0.3).then_some((low + high) / 2.0)
}

/// 두 블록을 잇는 자리. 마주 보는 면이 있으면 그 면끼리 이어 선이 곧게 가고,
/// 없으면 긴 블록에는 상대와 가까운 칸에 붙인다
fn anchors(from: &Node, to: &Node) -> ((f64, f64), (f64, f64)) {
    let (wide, deep) = (|n: &Node| (n.x, n.x + n.w), |n: &Node| (n.y, n.y + 1.0));
    if let Some(x) = shared(wide(from), wide(to)) {
        return ((x, from.y + 0.5), (x, to.y + 0.5));
    }
    let mid = |n: &Node| n.x + n.w / 2.0;
    if let Some(y) = shared(deep(from), deep(to)) {
        return ((mid(from), y), (mid(to), y));
    }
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

/// a에서 b 쪽으로 d만큼 간 곳. 짧은 구간에서는 절반을 넘지 않는다
fn toward(a: (f64, f64), b: (f64, f64), d: f64) -> (f64, f64) {
    let all = (b.0 - a.0).hypot(b.1 - a.1);
    let t = if all < 1.0 { 0.0 } else { (d / all).min(0.5) };
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

/// 바닥 격자를 따라 많아야 한 번 꺾어 가는 길: 출발, 꺾는 곳, 도착.
/// 양 끝은 블록의 테두리이고, 두 방향 중 블록에 덜 가려지는 쪽으로 꺾는다
fn route(l: &Lesson, show: &[String], f: &Flow) -> [(f64, f64); 3] {
    const N: usize = 120;
    const SHORT: f64 = 22.0; // 꺾은 뒤 이보다 짧으면 어디로 들어가는지 보이지 않는다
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
        let (start, end) = (path[first], path[last]);
        let straight = (p.0 - q.0).hypot(p.1 - q.1) < 1.0 || (r.0 - q.0).hypot(r.1 - q.1) < 1.0;
        // 꺾는 곳이 블록 안이면 남은 구간은 곧은 선이다
        let bends = !straight && first < N && last > N;
        let short = bends && [start, end].iter().any(|e| (e.0 - q.0).hypot(e.1 - q.1) < SHORT);
        let bend = if bends { q } else { between(start, end, N / 2) };
        (hidden + if short { N / 4 } else { 0 }, [start, bend, end])
    });
    let [one, two] = ways;
    if two.0 < one.0 { two.1 } else { one.1 }
}

/// 꺾은선의 모서리를 둥글린 경로
fn smooth(list: &[(f64, f64)]) -> String {
    let mut path = format!("M{:.1} {:.1}", list[0].0, list[0].1);
    for w in list.windows(3) {
        let (a, q, b) = (toward(w[1], w[0], 10.0), w[1], toward(w[1], w[2], 10.0));
        path += &format!("L{:.1} {:.1}Q{:.1} {:.1} {:.1} {:.1}", a.0, a.1, q.0, q.1, b.0, b.1);
    }
    let end = list[list.len() - 1];
    path + &format!("L{:.1} {:.1}", end.0, end.1)
}

/// 토큰이 블록 사이를 건너는 길. 두 블록을 잇는 선이 있으면 그 선을 따라간다
fn trail(l: &Lesson, s: &Step, from: (&str, f64), to: (&str, f64), width: f64) -> Vec<(f64, f64)> {
    let link = s.flows.iter().find_map(|f| {
        let along = f.from == from.0 && f.to == to.0;
        let against = f.from == to.0 && f.to == from.0;
        (along || against).then(|| {
            let mut path = route(l, &s.show, f);
            if against { path.reverse(); }
            path
        })
    });
    let ends = [from, to].map(|(id, slot)| seat(s, find(l, id), slot, width));
    [ends[0]].into_iter().chain(link.into_iter().flatten()).chain([ends[1]]).collect()
}

/// 모서리를 둥글린 다각형
fn rounded(corners: &[(f64, f64)], radius: f64) -> String {
    let n = corners.len();
    let path: String = (0..n)
        .map(|i| {
            let c = corners[i];
            let (a, b) = (toward(c, corners[(i + n - 1) % n], radius), toward(c, corners[(i + 1) % n], radius));
            format!("{}{:.1} {:.1}Q{:.1} {:.1} {:.1} {:.1}", if i == 0 { "M" } else { "L" }, a.0, a.1, c.0, c.1, b.0, b.1)
        })
        .collect();
    path + "Z"
}

fn find<'a>(l: &'a Lesson, id: &str) -> &'a Node {
    l.nodes.iter().find(|n| n.id == id).expect("없는 블록 id")
}

/// 이름을 폭에 맞춰 한두 줄로 나누고 글자 크기를 정한다. 너무 길면 없다
fn fit_name(text: &str, room: f64) -> Option<(Vec<String>, f64)> {
    let size = |lines: &[&str]| lines.iter().map(|t| NAME * room / text_width(t, NAME)).fold(NAME, f64::min);
    let halves = text.match_indices(' ').map(|(i, _)| vec![&text[..i], &text[i + 1..]]);
    let widest = |lines: &[&str]| lines.iter().map(|t| text_width(t, NAME)).fold(0.0, f64::max);
    // 한 줄로 들어가면 나누지 않고, 나눌 때 글자 크기가 같으면 두 줄의 길이가 고른 쪽을 고른다
    let best = std::iter::once(vec![text])
        .chain(halves)
        .map(|lines| (size(&lines), lines))
        .reduce(|a, b| if b.0 > a.0 + 0.1 || (a.1.len() == 2 && b.0 > a.0 - 0.1 && widest(&b.1) < widest(&a.1)) { b } else { a })?;
    (best.0 >= 9.5).then(|| (best.1.iter().map(|t| t.to_string()).collect(), best.0))
}

/// 앞면에 들어가는 이름. 사람은 앞면이 얇아 언제나 아래에 적는다
fn inner_name(n: &Node) -> Option<(Vec<String>, f64)> {
    if is_human(n) { None } else { fit_name(&n.label, name_room(n)) }
}

/// 블록 앞면의 이름이 들어갈 폭
fn name_room(n: &Node) -> f64 {
    if n.shape == Some(Shape::Drum) { 80.0 } else if n.w > 1.0 { n.w * CX - 18.0 } else { 2.0 * CX - 10.0 }
}

/// 블록 이름. 언제나 앞면에 적고, 긴 블록에서는 면을 따라 적는다. 사람이거나 두 줄로도 넘칠 때만 블록 아래에 적는다
fn name(n: &Node) -> impl IntoView + use<> {
    let (cx, cy) = center(n);
    let fitted = inner_name(n);
    let inside = fitted.is_some();
    let (lines, size) = fitted.unwrap_or_else(|| (vec![n.label.clone()], 11.5));
    let place = if inside && n.w > 1.0 {
        let (x, y) = iso(n.x + n.w / 2.0, n.y + 1.0);
        format!("matrix(1 {:.3} 0 1 {x:.1} {:.1})", CY / CX, y - H / 2.0 + 4.5)
    } else if inside {
        format!("translate({cx:.1} {:.1})", cy + CY + 17.0)
    } else {
        format!("translate({cx:.1} {:.1})", cy + H + n.w * CY + 18.0)
    };
    let step = size + 1.5;
    let top = -step * (lines.len() - 1) as f64 / 2.0;
    view! {
        <g
            transform=place
            text-anchor="middle"
            font-size=size
            font-weight="800"
            fill=inside.then_some(OUTLINE)
            class=if inside { "" } else { "fill-ink stroke-stage" }
            stroke-width=if inside { "0" } else { "4" }
            paint-order="stroke"
        >
            {lines.into_iter().enumerate().map(|(i, t)| view! { <text y=top + step * i as f64>{t}</text> }).collect_view()}
        </g>
    }
}

/// 윗면의 아이콘. 토큰이 놓이는 단계에서는 겹치지 않게 숨긴다
fn picture(l: StoredValue<Lesson>, step: Memo<usize>, n: &Node) -> Option<impl IntoView + use<>> {
    let path = icon::block(n.icon.as_deref()?)?;
    let (x, y) = center(n);
    let id = n.id.clone();
    let free = move || l.with_value(|l| !l.steps[step.get()].frames.iter().any(|f| f.at.values().any(|(at, _)| *at == id)));
    Some(view! {
        <path
            d=path
            class="move"
            transform=format!("translate({:.1} {:.1}) scale(0.92)", x - 11.0, y - 10.0)
            fill="none"
            stroke=OUTLINE
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            style:opacity=move || if free() { "1" } else { "0" }
        />
    })
}

/// 저장소를 나타내는 원통
fn drum(n: &Node) -> impl IntoView + use<> {
    const RX: f64 = 44.0;
    const RY: f64 = 22.0;
    let (x, y) = center(n);
    let paint = theme::paint(n.color);
    let body = format!("M{0} 0V{H}A{RX} {RY} 0 0 0 {RX} {H}V0A{RX} {RY} 0 0 0 {0} 0Z", -RX);
    let edge = format!("M{} 3A{RX} {RY} 0 0 0 {} 3", 3.0 - RX, RX - 3.0);
    view! {
        <g transform=format!("translate({x:.1} {y:.1})")>
            <ellipse cy=H + 8.0 rx=RX ry=RY class="fill-shade" filter="url(#soft)" />
            <path d=body fill=format!("url(#{paint}-side)") stroke=OUTLINE stroke-width="1.9" />
            <ellipse rx=RX ry=RY fill=format!("url(#{paint}-top)") stroke=OUTLINE stroke-width="1.9" />
            <path d=edge fill="none" stroke="#fff" stroke-opacity="0.75" stroke-width="1.6" />
        </g>
    }
}

/// 판 위에 선 사람. 여럿이면 셋을 그린다
fn people(n: &Node) -> impl IntoView + use<> {
    let (x, y) = center(n);
    let floor = y + H - height(n);
    let spots: &[(f64, f64, f64)] = if n.shape == Some(Shape::People) { &[(-23.0, -5.0, 0.72), (23.0, -5.0, 0.72), (0.0, 6.0, 0.8)] } else { &[(0.0, 2.0, 1.0)] };
    let paint = theme::paint(n.color);
    spots.iter().map(|&(dx, dy, size)| view! {
        <g transform=format!("translate({:.1} {:.1}) scale({size})", x + dx, floor + dy) stroke=OUTLINE stroke-width="1.9">
            <path d="M-17 0V-24A17 17 0 0 1 17 -24V0A17 7 0 0 1 -17 0Z" fill=format!("url(#{paint}-side)") />
            <circle cy="-50" r="12" fill="#fdf6ea" />
        </g>
    }).collect_view()
}

/// 점선 구역의 네 모서리. 시계 방향으로 뒤, 오른쪽, 앞, 왼쪽
fn zone_corners(l: &Lesson, z: &Zone) -> [(f64, f64); 4] {
    const PAD: f64 = 0.42;
    let nodes: Vec<&Node> = z.nodes.iter().map(|id| find(l, id)).collect();
    let low = |pick: fn(&Node) -> f64| nodes.iter().map(|n| pick(n)).fold(f64::MAX, f64::min) - PAD;
    let high = |pick: fn(&Node) -> f64| nodes.iter().map(|n| pick(n)).fold(f64::MIN, f64::max) + PAD;
    let (x1, x2, y1, y2) = (low(|n| n.x), high(|n| n.x + n.w), low(|n| n.y), high(|n| n.y + 1.0));
    [iso(x1, y1), iso(x2, y1), iso(x2, y2), iso(x1, y2)]
}

/// 구역 이름을 바닥에 눕혀 적을 자리: 시작점과 글자가 나아가는 세로 방향(내려가면 1, 올라가면 -1).
/// 앞쪽 두 변, 뒤쪽 두 변 순서로 변을 따라 밀어 보며 선, 블록, 말풍선에 가장 덜 가리는 곳을 고른다
fn zone_name(l: &Lesson, s: &Step, z: &Zone) -> ((f64, f64), f64) {
    const SIZE: f64 = 14.0;
    const SLIDES: usize = 12;
    let [back, right, front, left] = zone_corners(l, z);
    let long = text_width(&z.label, SIZE) + z.label.chars().count() as f64 * 1.4;
    let paths: Vec<_> = s.flows.iter().map(|f| route(l, &s.show, f)).collect();
    let shown: Vec<&Node> = s.show.iter().map(|id| find(l, id)).collect();
    let notes: Vec<_> = s.frames.iter().flat_map(|f| &f.notes).map(|(id, t)| note_box(l, s, find(l, id), t)).collect();
    let near = |p: (f64, f64), path: &[(f64, f64); 3]| {
        path.windows(2).any(|w| {
            let d = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            let t = (((p.0 - w[0].0) * d.0 + (p.1 - w[0].1) * d.1) / (d.0 * d.0 + d.1 * d.1).max(1.0)).clamp(0.0, 1.0);
            (w[0].0 + d.0 * t - p.0).hypot(w[0].1 + d.1 * t - p.1) < 9.0
        })
    };
    let blocked = |p: (f64, f64)| {
        paths.iter().any(|path| near(p, path))
            || shown.iter().any(|n| {
                let (cx, cy) = center(n);
                let (spots, tall) = name_spots(n);
                let named = spots.iter().any(|q| (p.0 - q.0).abs() < 9.0 && (p.1 - q.1).abs() < tall + 3.0);
                let body = is_human(n) && (p.0 - cx).abs() < 34.0 && p.1 < cy + H && p.1 > cy - 30.0;
                named || body || covers(n, p)
            })
            || notes.iter().any(|&(x, y, w)| (p.0 - x).abs() < w / 2.0 + 2.0 && (p.1 - y).abs() < 14.0)
    };
    let mut best = (usize::MAX, (left, 1.0));
    // 변의 두 끝, 글자가 나아가는 세로 방향, 변에서 글자 밑줄까지의 거리
    for (a, b, down, off) in [(left, front, 1.0, 17.0), (front, right, -1.0, 17.0), (left, back, -1.0, -7.0), (back, right, 1.0, -7.0)] {
        let side = (b.0 - a.0).hypot(b.1 - a.1);
        let room = (side - long - 16.0).max(0.0);
        for i in 0..=SLIDES {
            let t = (8.0 + room * i as f64 / SLIDES as f64) / side;
            let (x, y) = (a.0 + (b.0 - a.0) * t - down * 0.894 * off, a.1 + (b.1 - a.1) * t + 0.447 * off);
            let hits = (0..=24).filter(|k| {
                let d = long * *k as f64 / 24.0;
                // 글자의 밑줄과 윗줄에서 모두 잰다
                [-3.0, 13.0].iter().any(|h| blocked((x + d * 0.894 + down * 0.894 * h, y + d * 0.447 * down - 0.447 * h)))
            }).count();
            if hits < best.0 {
                best = (hits, ((x, y), down));
            }
        }
    }
    best.1
}

/// 한 덩어리를 묶는 점선 구역
fn zone(l: &Lesson, s: &Step, z: &Zone) -> impl IntoView + use<> {
    let ((x, y), down) = zone_name(l, s, z);
    view! {
        <path d=rounded(&zone_corners(l, z), 12.0) class="fill-card stroke-mute" fill-opacity="0.45" stroke-width="1.5" stroke-dasharray="6 5" />
        <text transform=format!("matrix(0.894 {:.3} {:.3} 0.447 {x:.1} {y:.1})", 0.447 * down, -0.894 * down) font-size="14" font-weight="800" letter-spacing="1.4" class="fill-mute">{z.label.clone()}</text>
    }
}

fn block(l: StoredValue<Lesson>, step: Memo<usize>, n: Node) -> impl IntoView {
    let id = n.id.clone();
    let shown = move || l.with_value(|l| l.steps[step.get()].show.contains(&id));
    let body = match n.shape {
        Some(Shape::Drum) => drum(&n).into_any(),
        Some(_) => view! { {cube(&n)} {people(&n)} }.into_any(),
        None => cube(&n).into_any(),
    };
    view! {
        <g class="move" style:opacity=move || if shown() { "1" } else { "0" }>
            {body}
            {picture(l, step, &n)}
            {name(&n)}
        </g>
    }
}

fn cube(n: &Node) -> impl IntoView + use<> {
    let (a, b) = (n.x + n.w, n.y + 1.0);
    let up = |(x, y): (f64, f64)| (x, y - height(n));
    let (back, right, front, left) = (iso(n.x, n.y), iso(a, n.y), iso(a, b), iso(n.x, b));
    let shape = rounded(&outline(n), 9.0);
    let top = points(&[up(back), up(right), up(front), up(left)]);
    let wall_r = points(&[up(front), up(right), right, front]);
    let edges = smooth(&[up(left), up(front), up(right)]);
    let shadow = rounded(&[back, right, front, left].map(|(x, y)| (x, y + 9.0)), 9.0);
    let clip = format!("block-{}", n.id);
    // 사람이 선 판은 사람보다 눈에 띄지 않게 회색으로 둔다
    let paint = if is_human(n) { "gray" } else { theme::paint(n.color) };

    view! {
        <path d=shadow class="fill-shade" filter="url(#soft)" />
        <clipPath id=clip.clone()><path d=shape.clone() /></clipPath>
        <g clip-path=format!("url(#{clip})")>
            <path d=shape.clone() fill=format!("url(#{paint}-side)") />
            <polygon points=wall_r fill="#3c2814" opacity="0.07" />
            <polygon points=top fill=format!("url(#{paint}-top)") />
            <path d=edges fill="none" stroke="#fff" stroke-opacity="0.75" stroke-width="1.6" />
        </g>
        <path d=shape fill="none" stroke=OUTLINE stroke-width="1.9" />
    }
}

/// 블록 이름이 지나는 점들과 글자 높이의 절반. 긴 블록의 이름은 면을 따라 기울어 있다
fn name_spots(n: &Node) -> ([(f64, f64); 9], f64) {
    let (cx, cy) = center(n);
    let widest = |lines: &[String], size: f64| lines.iter().map(|t| text_width(t, size)).fold(0.0, f64::max) / 2.0;
    let ((x, y), half, tall, slope) = match inner_name(n) {
        Some((lines, size)) if n.w > 1.0 => {
            let (x, y) = iso(n.x + n.w / 2.0, n.y + 1.0);
            ((x, y - H / 2.0), widest(&lines, size), 7.0 * lines.len() as f64, CY / CX)
        }
        Some((lines, size)) => ((cx, cy + CY + 13.0), widest(&lines, size), 7.0 * lines.len() as f64, 0.0),
        None => ((cx, cy + H + n.w * CY + 14.0), text_width(&n.label, 11.5) / 2.0, 7.0, 0.0),
    };
    (std::array::from_fn(|i| {
        let d = half * (i as f64 / 4.0 - 1.0);
        (x + d, y + d * slope)
    }), tall)
}

/// 말풍선의 가운데와 폭. 윗면의 토큰을 가리지 않게 긴 블록이나 토큰이 쌓인 블록에서는 더 높이 띄우고,
/// 뒤에 있는 블록의 이름을 가리면 가리지 않을 만큼만 옆이나 위로 옮긴다
fn note_box(l: &Lesson, s: &Step, n: &Node, text: &str) -> (f64, f64, f64) {
    let (cx, cy) = center(n);
    let w = text_width(text, 12.0) + 18.0;
    let tokens = pile(s, &n.id).len();
    let lift = if is_human(n) {
        if tokens == 0 { 0.0 } else { headroom(n) - 24.0 + (tokens - 1) as f64 * PILE }
    } else if n.w > 1.0 {
        (w / 2.0).min((n.w - 1.0) * CX / 2.0) * CY / CX
    } else {
        tokens.saturating_sub(1) as f64 * PILE
    };
    let y = cy - 52.0 - lift;
    let names: Vec<_> = s.show.iter().filter(|id| **id != n.id).map(|id| name_spots(find(l, id))).collect();
    let clear = |&(dx, dy): &(f64, f64)| {
        names.iter().all(|(spots, tall)| spots.iter().all(|p| (cx + dx - p.0).abs() >= w / 2.0 + 1.0 || (y + dy - p.1).abs() >= 10.0 + tall))
    };
    let (dx, dy) = (0..=8).map(|i| i as f64 * 7.0).flat_map(|d| [(0.0, -d.min(28.0)), (d, 0.0), (-d, 0.0)]).find(clear).unwrap_or_default();
    (cx + dx, y + dy, w)
}

/// 단계의 블록, 말풍선, 이름이 모두 들어가는 화면 범위. 크기는 늘 같고, 넘치는 단계에서만 넓힌다
fn frame_box(l: &Lesson, step: usize, view: (f64, f64)) -> (f64, f64, f64, f64) {
    let s = &l.steps[step];
    let (mut x1, mut x2, mut y1, mut y2) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    let mut fit = |x: f64, y: f64, half: f64| {
        (x1, x2) = (x1.min(x - half), x2.max(x + half));
        (y1, y2) = (y1.min(y), y2.max(y));
    };
    for n in s.show.iter().map(|id| find(l, id)) {
        let (cx, cy) = center(n);
        let (back, right, left) = (iso(n.x, n.y), iso(n.x + n.w, n.y), iso(n.x, n.y + 1.0));
        let stack = if n.w > 1.0 { 0 } else { pile(s, &n.id).len().saturating_sub(1) };
        fit(back.0, back.1 - H - 6.0 - headroom(n) - stack as f64 * PILE, 0.0);
        fit(right.0, right.1, 0.0);
        fit(left.0, left.1, 0.0);
        if inner_name(n).is_none() {
            fit(cx, cy + H + n.w * CY + 24.0, text_width(&n.label, 11.5) / 2.0);
        } else {
            fit(cx, cy + H + n.w * CY + 10.0, 0.0);
        }
    }
    for (x, y) in s.zones.iter().flat_map(|z| zone_corners(l, z)) {
        fit(x, y, 8.0);
    }
    for (id, text) in s.frames.iter().flat_map(|f| &f.notes) {
        let (x, y, w) = note_box(l, s, find(l, id), text);
        fit(x, y - 16.0, w / 2.0);
    }
    for (x, y) in s.flows.iter().flat_map(|f| route(l, &s.show, f)) {
        fit(x, y, 6.0);
    }
    let (w, h) = ((x2 - x1 + 24.0).max(view.0), (y2 - y1 + 12.0).max(view.1));
    ((x1 + x2 - w) / 2.0, (y1 + y2 - h) / 2.0, w, h)
}

/// 선을 따라 흐르는 점. 길이와 상관없이 같은 빠르기로 가고, 화살표를 덮기 전에 사라진다
fn dots(p: (f64, f64), q: (f64, f64), r: (f64, f64), color: &'static str) -> impl IntoView + use<> {
    const SPEED: f64 = 75.0; // 1초에 가는 거리
    let end = toward(r, q, 14.0);
    let long = (p.0 - q.0).hypot(p.1 - q.1) + (q.0 - end.0).hypot(q.1 - end.1);
    let time = (long / SPEED).max(1.2);
    let count = if long > 70.0 { 2 } else { 1 };
    let path = smooth(&[p, q, end]);
    (0..count)
        .map(|i| {
            let (dur, begin) = (format!("{time:.2}s"), format!("-{:.2}s", time * i as f64 / count as f64));
            view! {
                <circle r="4.3" fill=color stroke=OUTLINE stroke-width="1.4">
                    <animateMotion dur=dur.clone() begin=begin.clone() repeatCount="indefinite" path=path.clone() />
                    <animate attributeName="opacity" values="0;1;1;0" keyTimes="0;0.12;0.88;1" dur=dur begin=begin repeatCount="indefinite" />
                </circle>
            }
        })
        .collect_view()
}

/// 어두운 바탕에서도 보이는 알약 모양의 이름표
fn tag(w: f64, h: f64) -> impl IntoView {
    view! {
        <rect x=-w / 2.0 y=-h / 2.0 + 2.0 width=w height=h rx=h / 2.0 class="fill-edge" />
        <rect x=-w / 2.0 y=-h / 2.0 width=w height=h rx=h / 2.0 class="fill-card stroke-edge" stroke-width="1.3" />
    }
}

/// 토큰이 지금 있는 곳
#[derive(Clone, Default, PartialEq)]
struct Place {
    node: String,
    slot: f64,
    visible: bool,
    /// 여기까지 온 길. 처음 나타날 때는 비어 있다
    path: Vec<(f64, f64)>,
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

    let view = if browser::is_narrow() { SMALL_VIEW } else { VIEW };
    let bounds = Memo::new(move |_| lesson.with_value(|l| frame_box(l, step.get(), view)));
    let view_box = move || { let (x, y, w, h) = bounds.get(); format!("{x:.0} {y:.0} {w:.0} {h:.0}") };
    // 바닥 격자는 화면보다 조금 넓게 깔아 가장자리에서 흐려지게 한다
    let floor = move || { let (x, y, w, h) = bounds.get(); (x - w * 0.15, y - h * 0.1, w * 1.3, h * 1.2) };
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
                    let [p, q, r] = route(l, &s.show, f);
                    // 화살표는 블록 바로 앞에서 멈추고, 관계선은 블록에 닿는다
                    let (p, r) = if f.uml.is_none() { (toward(p, q, GAP / 2.0), toward(r, q, GAP)) } else { (p, r) };
                    let path = smooth(&[p, q, r]);
                    // 표기법을 보여 주는 선에는 움직이는 점을 얹지 않는다
                    let dots = f.uml.is_none().then(|| dots(p, q, r, theme::hex(f.color)));
                    let dash = f.uml.is_some_and(Uml::dashed).then_some("7 5");
                    view! {
                        <path d=path.clone() class="stroke-ink" stroke-width="1.9" fill="none" stroke-linecap="round" stroke-dasharray=dash marker-end=line_end(f.uml) />
                        <g class="flow">{dots}</g>
                    }
                })
                .collect_view()
        })
    };

    let zones = move || lesson.with_value(|l| { let s = &l.steps[step.get()]; s.zones.iter().map(|z| zone(l, s, z)).collect_view() });

    let notes = move || {
        lesson.with_value(|l| {
            frame.with(|f| {
                f.notes
                    .iter()
                    .map(|(id, text)| {
                        let (x, y, w) = note_box(l, &l.steps[step.get()], find(l, id), text);
                        view! {
                            <g transform=format!("translate({x:.1} {y:.1})") text-anchor="middle">
                                {tag(w, 23.0)}
                                <text y="4" font-size="12" font-weight="600" class="fill-ink">{text.clone()}</text>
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
                    // 선과 점을 가리지 않게 선의 바로 아래쪽 빈 곳에 놓는다. 사람은 이름이 아래에 있으므로 위쪽에 놓는다
                    let above = is_human(find(l, if b.1 > a.1 { &f.from } else { &f.to }));
                    let (up, along) = if above { (-1.0, 0.5) } else { (1.0, 0.6) };
                    let side = if (b.0 - a.0) * (b.1 - a.1) > 0.0 { -up } else { up };
                    let (x, y) = (a.0 + (b.0 - a.0) * along + side * (w / 2.0 + 2.0), a.1 + (b.1 - a.1) * along + 15.0 * up);
                    Some(view! {
                        <g transform=format!("translate({x:.1} {y:.1})") text-anchor="middle">
                            {tag(w, 21.0)}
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
            let text = Memo::new(move |_| frame.with(|f| f.labels.get(&id).cloned()).unwrap_or_else(|| t.label.clone()));
            let w = move || text.with(|t| (text_width(t, 12.5) + 14.0).max(30.0));
            let id = t.id.clone();
            // 사라질 때는 마지막 자리에서 흐려지고, 다시 나타날 때는 건너오지 않고 새 자리에서 바로 보인다
            let place = Memo::new(move |old: Option<&Place>| {
                let old = old.cloned().unwrap_or_default();
                let step = step.get();
                let Some((node, slot)) = frame.with(|f| f.at.get(&id).cloned()) else {
                    return Place { visible: false, path: Vec::new(), ..old };
                };
                let path = if old.visible && (&old.node, old.slot) != (&node, slot) {
                    lesson.with_value(|l| trail(l, &l.steps[step], (&old.node, old.slot), (&node, slot), w()))
                } else {
                    Vec::new()
                };
                Place { node, slot, visible: true, path }
            });
            let at = move || lesson.with_value(|l| place.with(|p| if p.node.is_empty() { (0.0, 0.0) } else { seat(&l.steps[step.get()], find(l, &p.node), p.slot, w()) }));
            let ride = NodeRef::<svg::AnimateMotion>::new();
            Effect::new(move |_| {
                let path = place.with(|p| p.path.clone());
                let (Some(el), Some(&(x, y))) = (ride.get(), path.last()) else { return };
                if browser::prefers_less_motion() { return; }
                let path: Vec<_> = path.iter().map(|p| (p.0 - x, p.1 - y)).collect();
                let _ = el.set_attribute("path", &smooth(&path));
                let _ = el.unchecked_ref::<SvgAnimationElement>().begin_element();
            });
            view! {
                <g transform=move || { let (x, y) = at(); format!("translate({x:.1} {y:.1})") } text-anchor="middle">
                    <g class="move" style:opacity=move || if place.with(|p| p.visible) { "1" } else { "0" }>
                        <animateMotion
                            node_ref=ride
                            begin="indefinite"
                            dur="0.95s"
                            calcMode="spline"
                            keyPoints="0;1"
                            keyTimes="0;1"
                            keySplines="0.4 0 0.3 1"
                        />
                        <rect x=move || -w() / 2.0 y="-12" width=w height="24" rx="12" fill=theme::hex(t.color) stroke=OUTLINE stroke-width="1.6" />
                        <text y="4.5" font-size="12.5" font-weight="700" fill=OUTLINE>{text}</text>
                    </g>
                </g>
            }
        })
        .collect_view();

    view! {
        <svg node_ref=svg_ref viewBox=view_box class="size-full overflow-visible" role="img" aria-label=label>
            <defs>
                {theme::PAINTS.map(|c| ["top", "side"].map(|face| view! {
                    <linearGradient id=format!("{c}-{face}") x1="0" y1="0" x2="1" y2="1">
                        <stop offset="0" style=format!("stop-color:var(--{c}-{face}-1)") />
                        <stop offset="1" style=format!("stop-color:var(--{c}-{face}-2)") />
                    </linearGradient>
                }).into_iter().collect_view()).into_iter().collect_view()}
                <filter id="soft" x="-20%" y="-40%" width="140%" height="180%"><feGaussianBlur stdDeviation="5" /></filter>
                <pattern id="tiles" width=CX / 2.0 height=CY / 2.0 patternUnits="userSpaceOnUse">
                    <path d=format!("M0 0L{0} {1}M{0} 0L0 {1}", CX / 2.0, CY / 2.0) class="stroke-gridline" fill="none" stroke-width="0.8" />
                </pattern>
                <radialGradient id="fade">
                    <stop offset="0.3" stop-color="#fff" />
                    <stop offset="1" stop-color="#fff" stop-opacity="0" />
                </radialGradient>
                <mask id="floor"><rect x=move || floor().0 y=move || floor().1 width=move || floor().2 height=move || floor().3 fill="url(#fade)" /></mask>
                <marker id="arrow" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="10" markerHeight="10" orient="auto" markerUnits="userSpaceOnUse">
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
            <rect x=move || floor().0 y=move || floor().1 width=move || floor().2 height=move || floor().3 fill="url(#tiles)" mask="url(#floor)" />
            {zones}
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
    use super::{frame_box, VIEW};
    use crate::content::{lessons_of, load_exams, Lang};

    /// 레슨의 좌표로 선과 화면 범위를 계산할 때 멈추지 않는지 검사한다
    #[test]
    fn every_scene_can_be_laid_out() {
        for lang in [Lang::En, Lang::Ko] {
            for l in load_exams(lang).iter().flat_map(|e| lessons_of(e, lang)) {
                for step in 0..l.steps.len() {
                    let (x, y, w, h) = frame_box(&l, step, VIEW);
                    assert!([x, y, w, h].iter().all(|v| v.is_finite()), "{} {step}", l.id);
                }
            }
        }
    }
}
