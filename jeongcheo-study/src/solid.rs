//! 입체 도형: 바닥 격자의 투영, 둥근 상자, 받침 위에 세우는 소품

use crate::icon;
use leptos::prelude::*;

pub const CX: f64 = 56.0; // 격자 한 칸의 가로 절반
pub const CY: f64 = 28.0; // 격자 한 칸의 세로 절반
pub const OUTLINE: &str = "#463830";
const STROKE: f64 = 1.4;

pub type Point = (f64, f64);

/// 바닥 격자 좌표를 화면 좌표로 바꾼다 (아이소메트릭 투영)
pub fn iso(x: f64, y: f64) -> Point {
    ((x - y) * CX, (x + y) * CY)
}

/// a에서 b 쪽으로 d만큼 간 곳. 짧은 구간에서는 절반을 넘지 않는다
pub fn toward(a: Point, b: Point, d: f64) -> Point {
    let all = (b.0 - a.0).hypot(b.1 - a.1);
    let t = if all < 1.0 { 0.0 } else { (d / all).min(0.5) };
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

/// 모서리를 둥글린 다각형
pub fn rounded(corners: &[Point], radius: f64) -> String {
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

/// 바닥에 놓인 상자. x, y는 격자에서 차지하는 구간이고, lift 만큼 떠서 tall 만큼 솟는다
#[derive(Clone, Copy)]
pub struct Solid {
    pub x: (f64, f64),
    pub y: (f64, f64),
    pub lift: f64,
    pub tall: f64,
}

impl Solid {
    /// 가운데 (x, y)에서 양쪽으로 w, d 만큼 뻗은 상자
    fn around((x, y): Point, (w, d): Point, lift: f64, tall: f64) -> Self {
        Solid { x: (x - w, x + w), y: (y - d, y + d), lift, tall }
    }

    /// 높이 h 에서 본 네 모서리: 뒤, 오른쪽, 앞, 왼쪽
    fn ring(&self, h: f64) -> [Point; 4] {
        let ((x0, x1), (y0, y1)) = (self.x, self.y);
        [iso(x0, y0), iso(x1, y0), iso(x1, y1), iso(x0, y1)].map(|(x, y)| (x, y - h))
    }

    /// 겉모양. 시계 방향의 육각형
    pub fn outline(&self) -> [Point; 6] {
        let [back, right_up, _, left_up] = self.ring(self.lift + self.tall);
        let [_, right, front, left] = self.ring(self.lift);
        [back, right_up, right, front, left, left_up]
    }

    /// 왼쪽 앞면에 그림을 그릴 때 쓰는 변환. 가운데가 원점이고 x축이 면을 따라 내려간다
    fn face(&self) -> String {
        let (x, y) = iso((self.x.0 + self.x.1) / 2.0, self.y.1);
        format!("matrix(1 {:.3} 0 1 {x:.1} {:.1})", CY / CX, y - self.lift - self.tall / 2.0)
    }

    /// 왼쪽 앞면의 가로 길이
    fn wide(&self) -> f64 {
        (self.x.1 - self.x.0) * CX
    }

    pub fn draw(&self, paint: &str, radius: f64) -> impl IntoView + use<> {
        let hull = self.outline();
        let [_, right_up, right, front, _, left_up] = hull;
        let top = self.ring(self.lift + self.tall);
        let front_up = top[2];
        // 오른쪽 벽. 둥근 모서리 밖으로 나가지 않게 모서리마다 안쪽으로 당긴다
        let wall = [front_up, toward(right_up, front_up, radius), toward(right_up, right, radius), toward(right, right_up, radius), toward(right, front, radius), toward(front, right, radius), toward(front, front_up, radius * 0.4)];
        let list = |p: &[Point]| p.iter().map(|(x, y)| format!("{x:.1},{y:.1} ")).collect::<String>();
        let shine = [toward(left_up, front_up, radius * 0.6), front_up, toward(right_up, front_up, radius * 0.6)];
        let fill = |face: &str| format!("fill:var(--{paint}-{face})");
        view! {
            <path d=rounded(&hull, radius) style=fill("left") stroke=OUTLINE stroke-width=STROKE />
            <polygon points=list(&wall) style=fill("right") />
            <path d=rounded(&top, radius) style=fill("top") />
            <polyline points=list(&shine) fill="none" stroke="#fff" stroke-opacity="0.7" stroke-width="1.1" stroke-linejoin="round" />
            <path d=rounded(&hull, radius) fill="none" stroke=OUTLINE stroke-width=STROKE />
        }
    }
}

/// 원기둥. base 는 바닥의 가운데이다
fn cylinder((x, y): Point, rx: f64, tall: f64, paint: &str, bands: usize) -> impl IntoView + use<> {
    let ry = rx / 2.0;
    let arc = |h: f64| format!("M{:.1} {h:.1}A{rx} {ry} 0 0 0 {rx:.1} {h:.1}", -rx);
    let body = format!("M{0:.1} {tall:.1}V0H{rx:.1}V{tall:.1}A{rx} {ry} 0 0 1 {0:.1} {tall:.1}Z", -rx);
    // 오른쪽이 살짝 어두워 둥글게 보인다
    let dim = format!("M{0:.1} {1:.1}V{2:.1}A{rx} {ry} 0 0 0 {rx:.1} 0V{tall:.1}A{rx} {ry} 0 0 1 {0:.1} {1:.1}Z", rx * 0.35, tall + ry * 0.937, ry * 0.937);
    let fill = |face: &str| format!("fill:var(--{paint}-{face})");
    view! {
        <g transform=format!("translate({x:.1} {:.1})", y - tall) stroke=OUTLINE stroke-width=STROKE>
            <path d=body style=fill("left") />
            <path d=dim style=fill("right") stroke="none" />
            {(1..=bands).map(|i| view! { <path d=arc(tall * i as f64 / (bands + 1) as f64) fill="none" stroke-width="1.1" /> }).collect_view()}
            <ellipse rx=rx ry=ry style=fill("top") />
        </g>
    }
}

/// 저장소를 나타내는 원통. 윗면까지의 높이는 DRUM 이다
pub const DRUM: f64 = 22.0;
pub fn drum((x, y): Point, lift: f64, paint: &str) -> impl IntoView + use<> {
    let (x, y) = iso(x, y);
    cylinder((x, y - lift), 30.0, DRUM, paint, 2)
}

/// 사람 모양의 말. 키는 PAWN 이다
pub const PAWN: f64 = 50.0;
fn pawn((x, y): Point, size: f64, paint: &str) -> impl IntoView + use<> {
    view! {
        <g transform=format!("translate({x:.1} {y:.1}) scale({size})")>
            {cylinder((0.0, 0.0), 16.0, 4.0, "white", 0)}
            {cylinder((0.0, -4.0), 10.5, 26.0, paint, 0)}
            <circle cy="-41" r="9.5" style=format!("fill:var(--{paint}-top)") stroke=OUTLINE stroke-width=STROKE />
            <path d="M-5 -45a6 6 0 0 1 4 -3" fill="none" stroke="#fff" stroke-width="1.8" stroke-linecap="round" />
        </g>
    }
}

/// 받침 위에 선 사람. 여럿이면 셋을 그린다
pub fn people(at: Point, lift: f64, paint: &str, many: bool) -> impl IntoView + use<> {
    let (x, y) = iso(at.0, at.1);
    let spots: &[(f64, f64, f64)] = if many { &[(-24.0, 0.0, 0.76), (24.0, 0.0, 0.76), (0.0, 9.0, 0.8)] } else { &[(0.0, 3.0, 1.0)] };
    spots.iter().map(|&(dx, dy, size)| pawn((x + dx, y - lift + dy), size, paint)).collect_view()
}

/// 소품이 차지하는 높이
pub const PROP: f64 = 38.0;

/// 블록의 icon 값에 맞는 소품. 모양이 따로 없는 것은 아이콘을 그린 카드로 세운다
pub fn prop(name: &str, at: Point, lift: f64, color: &str) -> Option<AnyView> {
    let path = icon::block(name)?;
    let ink = |d: String, color: &'static str, width: f64| view! { <path d=d fill="none" stroke=color stroke-width=width stroke-linecap="round" stroke-linejoin="round" /> };
    Some(match name {
        "user" => pawn({ let (x, y) = iso(at.0, at.1); (x, y - lift + 2.0) }, 0.76, color).into_any(),
        "disk" => { let (x, y) = iso(at.0, at.1); cylinder((x, y - lift), 22.0, 26.0, "gray", 2).into_any() }
        "chip" => {
            let legs: String = (0..5).map(|i| {
                let d = i as f64 * 0.13 - 0.26;
                let ((ax, ay), (bx, by)) = (iso(at.0 + d, at.1 + 0.33), iso(at.0 + 0.33, at.1 + d));
                format!("M{ax:.1} {:.1}l-5 2.5v4M{bx:.1} {:.1}l5 2.5v4", ay - lift - 4.0, by - lift - 4.0)
            }).collect();
            view! {
                {ink(legs, "#8d857e", 2.4)}
                {Solid::around(at, (0.33, 0.33), lift, 8.0).draw("dark", 3.0)}
                {Solid::around(at, (0.2, 0.2), lift + 8.0, 4.0).draw("white", 3.0)}
            }.into_any()
        }
        "layers" => (0..3).map(|i| Solid::around(at, (0.28, 0.28), lift + i as f64 * 9.0, 5.0).draw(if i == 2 { color } else { "white" }, 4.0)).collect_view().into_any(),
        "server" => {
            let rack = Solid::around(at, (0.27, 0.24), lift, PROP - 2.0);
            let half = rack.wide() / 2.0 - 4.0;
            let slots = (0..3).map(|i| {
                let y = i as f64 * 10.0 - 14.0;
                view! {
                    <rect x=-half y=y width=half * 2.0 height="7.5" rx="1.5" fill="#3a3532" />
                    <path d=format!("M{:.1} {:.1}h.01M{:.1} {:.1}h6", half - 3.5, y + 3.8, 3.0 - half, y + 3.8) stroke=if i == 0 { "#f0a070" } else { "#bcd8b4" } stroke-width="2.2" stroke-linecap="round" />
                }
            }).collect_view();
            view! { {rack.draw("white", 3.5)}<g transform=rack.face()>{slots}</g> }.into_any()
        }
        "memory" => {
            let stick = Solid::around(at, (0.42, 0.04), lift + 3.0, 24.0);
            let chips = (0..4).map(|i| view! { <rect x=i as f64 * 11.0 - 21.0 y="-7.5" width="8.5" height="12" rx="1" fill="#4a4f4c" stroke="#33302d" stroke-width="0.8" /> }).collect_view();
            view! {
                {stick.draw("green", 2.0)}
                <g transform=stick.face()>{chips}<path d="M-21 9.6H21" stroke="#e0b25c" stroke-width="3" stroke-dasharray="2.4 1.4" /></g>
            }.into_any()
        }
        "window" => {
            let foot = Solid::around(at, (0.18, 0.16), lift, 3.0);
            let screen = Solid::around(at, (0.37, 0.05), lift + 7.0, 30.0);
            let half = screen.wide() / 2.0 - 3.0;
            view! {
                {foot.draw("white", 3.0)}
                {screen.draw("white", 2.5)}
                <g transform=screen.face()>
                    <rect x=-half y="-12" width=half * 2.0 height="22" rx="1.5" fill="#8fa9b4" stroke=OUTLINE stroke-width="0.9" />
                    <path d=format!("M{:.1} -8h9M{:.1} -3h15", 4.0 - half, 4.0 - half) stroke="#fff" stroke-opacity="0.8" stroke-width="1.8" stroke-linecap="round" />
                </g>
            }.into_any()
        }
        _ => {
            let card = Solid::around(at, (0.34, 0.05), lift, PROP - 2.0);
            let half = card.wide() / 2.0;
            let dark = name == "code";
            let line = if dark { "#f6d58e" } else { OUTLINE };
            view! {
                {card.draw(if dark { "dark" } else { "white" }, 2.5)}
                <g transform=card.face()>
                    <path d=format!("M{0:.1} -17.2H{half:.1}V-11H{0:.1}Z", -half + 0.7) style=format!("fill:var(--{color}-left)") />
                    <path d=path transform="translate(-10.5 -8) scale(0.875)" fill="none" stroke=line stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
                </g>
            }.into_any()
        }
    })
}

