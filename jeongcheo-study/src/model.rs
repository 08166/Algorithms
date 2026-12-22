//! 학습 내용의 형식. 화면이나 브라우저를 알지 못한다

use serde::Deserialize;
use std::collections::HashMap;

/// 화면 공통 문구. lessons/ui.json 에 있다
#[derive(Deserialize, Clone)]
pub struct Ui {
    pub site: String,
    pub menu: String,
    pub course: String,
    pub soon: String,
    pub progress: String,
    pub lesson: String,
    pub step: String,
    pub flow: String,
    pub replay: String,
    pub pause: String,
    pub play: String,
    pub back: String,
    pub next: String,
    pub next_lesson: String,
    pub last: String,
    pub key: String,
    pub source: String,
    pub learn: String,
    pub hint: String,
    pub correct: String,
    pub wrong: String,
    pub scene: String,
    pub search: String,
    pub no_result: String,
    pub theme: String,
    pub language: String,
    pub code: String,
    pub count: String,
    pub minutes: String,
    pub steps: String,
    pub changed: String,
    pub learn_tab: String,
    pub practice: Page,
    pub textbook: Page,
    pub cheatsheets: Page,
    pub problem: String,
    pub idea: String,
    pub solution: String,
    pub recap: String,
}

/// 레슨이 아닌 화면의 메뉴 이름, 제목, 소개
#[derive(Deserialize, Clone)]
pub struct Page {
    pub name: String,
    pub title: String,
    pub intro: String,
}

impl Ui {
    pub fn kind(&self, kind: Kind) -> &str {
        match kind {
            Kind::Problem => &self.problem,
            Kind::Idea => &self.idea,
            Kind::Solution => &self.solution,
            Kind::Recap => &self.recap,
        }
    }
}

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
    /// 대조할 책의 위치. 예: SECTION 01, 1-25쪽
    pub source: Option<String>,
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

fn one() -> f64 {
    1.0
}
