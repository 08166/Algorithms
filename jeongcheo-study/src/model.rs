use serde::Deserialize;
use std::collections::HashMap;

/// 왼쪽 메뉴의 과목. 목록은 lessons/course.json 에 있다
#[derive(Deserialize, Clone)]
pub struct Course {
    pub title: String,
    pub color: Color,
    pub lessons: Vec<Entry>,
}

#[derive(Deserialize, Clone)]
pub struct Entry {
    pub id: String,
    pub title: String,
}

/// 레슨 하나 = lessons/ 폴더의 JSON 파일 하나
#[derive(Deserialize, Clone)]
pub struct Lesson {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub learn: Vec<String>,
    pub metrics: Vec<Metric>,
    pub nodes: Vec<Node>,
    pub tokens: Vec<Token>,
    pub steps: Vec<Step>,
    pub quiz: Vec<Quiz>,
}

#[derive(Deserialize, Clone)]
pub struct Metric {
    pub id: String,
    pub label: String,
}

/// 무대 위의 블록. x, y는 바닥 격자 좌표, w는 가로 칸 수
#[derive(Deserialize, Clone)]
pub struct Node {
    pub id: String,
    pub label: String,
    pub color: Color,
    pub x: f64,
    pub y: f64,
    #[serde(default = "one")]
    pub w: f64,
}

/// 블록 사이를 옮겨 다니는 동그라미
#[derive(Deserialize, Clone)]
pub struct Token {
    pub id: String,
    pub label: String,
    pub color: Color,
}

#[derive(Deserialize, Clone)]
pub struct Step {
    pub short: String,
    pub kind: Kind,
    pub title: String,
    pub body: Vec<String>,
    pub key: Option<String>,
    #[serde(default)]
    pub metrics: HashMap<String, String>,
    pub show: Vec<String>,
    /// 차례로 재생되는 장면들. 마지막 장면에서 멈춘다
    pub frames: Vec<Frame>,
    #[serde(default)]
    pub flows: Vec<Flow>,
    #[serde(default)]
    pub gantt: Vec<Bar>,
}

#[derive(Deserialize, Clone, Default, PartialEq)]
#[serde(default)]
pub struct Frame {
    /// 토큰 id -> (블록 id, 블록 안에서 몇 번째 칸)
    pub at: HashMap<String, (String, f64)>,
    /// 블록 id -> 블록 위에 띄울 말풍선
    pub notes: HashMap<String, String>,
    /// 아래 막대를 앞에서부터 몇 개 보여 줄지
    pub bars: usize,
}

#[derive(Deserialize, Clone)]
pub struct Flow {
    pub from: String,
    pub to: String,
    pub color: Color,
    pub label: Option<String>,
}

#[derive(Deserialize, Clone)]
pub struct Bar {
    pub label: String,
    pub len: u32,
    pub color: Color,
}

#[derive(Deserialize, Clone)]
pub struct Quiz {
    pub q: String,
    pub choices: Vec<String>,
    pub answer: usize,
    pub why: String,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Problem,
    Idea,
    Solution,
    Recap,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Problem => "문제",
            Kind::Idea => "개념",
            Kind::Solution => "해결",
            Kind::Recap => "정리",
        }
    }
    pub fn class(self) -> &'static str {
        match self {
            Kind::Problem => "bg-red-200",
            Kind::Idea => "bg-violet-200",
            Kind::Solution => "bg-lime-200",
            Kind::Recap => "bg-amber-200",
        }
    }
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Color {
    Blue,
    Orange,
    Green,
    Purple,
    Red,
    Gray,
}

impl Color {
    pub fn hex(self) -> &'static str {
        match self {
            Color::Blue => "#b9cdf0",
            Color::Orange => "#f2c48d",
            Color::Green => "#b5d79a",
            Color::Purple => "#d3c5ee",
            Color::Red => "#eda79b",
            Color::Gray => "#ddd5c8",
        }
    }
}

fn one() -> f64 {
    1.0
}

/// 레슨을 추가할 때는 JSON을 만들고 여기에 한 줄만 더한다
const FILES: &[&str] = &[
    include_str!("../lessons/process-state.json"),
    include_str!("../lessons/cpu-scheduling.json"),
    include_str!("../lessons/page-replacement.json"),
    include_str!("../lessons/transaction.json"),
];

pub fn load_lessons() -> Vec<Lesson> {
    FILES
        .iter()
        .map(|s| serde_json::from_str(s).expect("레슨 JSON 형식 오류"))
        .collect()
}

pub fn load_courses() -> Vec<Course> {
    serde_json::from_str(include_str!("../lessons/course.json")).expect("course.json 형식 오류")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// JSON의 오타(없는 블록·토큰·지표 id, 범위를 벗어난 번호)를 잡아낸다
    #[test]
    fn lessons_are_consistent() {
        let courses = load_courses();
        for l in load_lessons() {
            let listed = courses.iter().flat_map(|c| &c.lessons).filter(|e| e.id == l.id).count();
            assert_eq!(listed, 1, "{}: course.json 에 한 번만 있어야 함", l.id);
            for (i, s) in l.steps.iter().enumerate() {
                let at = format!("{} {}단계", l.id, i + 1);
                assert!(!s.frames.is_empty(), "{at}: 장면이 없음");
                for id in &s.show {
                    assert!(l.nodes.iter().any(|n| &n.id == id), "{at}: 블록 {id} 없음");
                }
                for f in &s.frames {
                    for (t, (n, _)) in &f.at {
                        assert!(l.tokens.iter().any(|x| &x.id == t), "{at}: 토큰 {t} 없음");
                        assert!(s.show.contains(n), "{at}: 블록 {n} 이 화면에 없음");
                    }
                    for n in f.notes.keys() {
                        assert!(s.show.contains(n), "{at}: 말풍선 블록 {n} 이 화면에 없음");
                    }
                    assert!(f.bars <= s.gantt.len(), "{at}: 막대 개수 초과");
                }
                for f in &s.flows {
                    assert!(s.show.contains(&f.from) && s.show.contains(&f.to), "{at}: 선 오류");
                }
                for m in s.metrics.keys() {
                    assert!(l.metrics.iter().any(|x| &x.id == m), "{at}: 지표 {m} 없음");
                }
            }
            for q in &l.quiz {
                assert!(q.answer < q.choices.len(), "{}: 정답 번호 오류", l.id);
            }
        }
    }
}
