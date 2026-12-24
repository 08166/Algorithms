//! 기출문제와 모의고사의 형식, 출제, 채점. 화면이나 브라우저를 알지 못한다

use crate::{content::{parse, Lang}, model::{Course, Lesson}};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const UI: &str = include_str!("../exams/ui.json");
const FORMATS: &str = include_str!("../exams/formats.json");

/// 기출문제를 추가할 때는 exams/ 와 papers/ 에 JSON과 PDF를 넣고 여기에 한 줄만 더한다
const SETS: &[&str] = &[
    include_str!("../exams/industrial-2027-12-12.json"),
    include_str!("../exams/industrial-2027-11-11.json"),
];

pub const CHOICES: usize = 4;
const PASS_AVERAGE: f64 = 60.0;
const PASS_SUBJECT: f64 = 40.0;

/// 기출문제와 모의고사 화면의 문구. exams/ui.json 에 있다
#[derive(Deserialize, Clone)]
pub struct Words {
    pub format: String,
    pub none: String,
    pub about_past: String,
    pub source: String,
    pub original: String,
    pub not_real: String,
    pub open: String,
    #[serde(rename = "continue")]
    pub continue_: String,
    pub retry: String,
    pub see_result: String,
    pub resume: String,
    pub finished: String,
    pub quiz_name: String,
    pub quiz_about: String,
    pub quiz_start: String,
    pub real_name: String,
    pub real_about: String,
    pub real_start: String,
    pub real_short: String,
    pub real_title: String,
    pub about_mock: String,
    pub all: String,
    pub subject: String,
    pub solved: String,
    pub subject_at: String,
    pub question: String,
    pub at: String,
    pub choice: String,
    pub layout: String,
    pub layout_ui: String,
    pub layout_pdf: String,
    pub pages: String,
    pub columns: String,
    pub zoom: String,
    pub hidden_key: String,
    pub figure: String,
    pub back: String,
    pub time: String,
    pub answered: String,
    pub submit: String,
    pub sheet: String,
    pub picked: String,
    pub flag: String,
    pub blank: String,
    pub close: String,
    pub previous: String,
    pub next: String,
    pub loading: String,
    pub failed: String,
    pub confirm: String,
    pub confirm_blank: String,
    pub confirm_about: String,
    pub confirm_flags: String,
    pub submit_anyway: String,
    pub keep: String,
    pub result: String,
    pub untried: String,
    pub time_up: String,
    pub pass: String,
    pub low: String,
    pub floor: String,
    pub average: String,
    pub points: String,
    pub correct: String,
    pub wrong: String,
    pub your_answer: String,
    pub right_answer: String,
    pub why: String,
    pub lesson: String,
    pub only_wrong: String,
    pub redraw: String,
}

/// 시험마다 다른 과목과 시간
#[derive(Deserialize, Clone)]
pub struct Format {
    pub exam: String,
    pub minutes: u32,
    pub per_subject: usize,
    pub subjects: Vec<Subject>,
}

#[derive(Deserialize, Clone)]
pub struct Subject {
    pub name: String,
    /// 이 과목의 문제를 뽑을 코스. course.json 의 제목으로 적는다
    pub courses: Vec<String>,
}

impl Format {
    pub fn questions(&self) -> usize {
        self.per_subject * self.subjects.len()
    }
}

/// 기출문제 한 회. 문제 문장은 원본 PDF에서 읽고, 여기에는 답과 해설과 PDF 안의 위치만 적는다
#[derive(Deserialize, Clone)]
pub struct PastSet {
    pub id: String,
    pub exam: String,
    pub name: String,
    pub pdf: Pdf,
    pub questions: Vec<PastQuestion>,
}

/// 원본 문제지
#[derive(Deserialize, Clone)]
pub struct Pdf {
    pub file: String,
    pub source: Source,
    pub pages: usize,
    /// 한 쪽의 너비와 높이
    pub size: [f64; 2],
    /// 한 쪽을 나눈 단: 왼쪽, 위, 너비, 높이. 크게 볼 때는 단 하나가 화면 너비를 채운다
    pub columns: Vec<[f64; 4]>,
    /// 문제지에 인쇄된 정답표의 자리. 제출하기 전에는 가린다
    pub key: Area,
}

#[derive(Deserialize, Clone)]
pub struct Source {
    pub name: String,
    pub url: String,
}

/// PDF 안의 영역: 쪽(1부터), 왼쪽, 위, 너비, 높이. 단위는 포인트
pub type Area = [f64; 5];

#[derive(Deserialize, Clone)]
pub struct PastQuestion {
    /// 1부터 센 정답 번호
    pub answer: usize,
    pub lesson: String,
    /// 단이나 쪽이 바뀌면 영역이 여러 개다
    pub stem: Vec<Area>,
    /// 문제에 딸린 그림, 표, 코드. 이것만 그림으로 보여 준다
    pub figure: Vec<Area>,
    /// 문제와 보기 네 개의 줄바꿈을 잇는 법. 줄이 바뀐 곳마다 단어 중간이면 +, 단어 사이면 빈칸.
    /// 글자가 없고 그림뿐인 보기는 None
    pub breaks: Vec<Option<String>>,
    pub choices: Vec<Vec<Area>>,
    /// 보기마다 맞거나 틀린 이유
    pub notes: Vec<String>,
}

/// 화면에 내는 문제 하나. 기출문제와 레슨 문제가 같은 화면을 쓴다
#[derive(Clone)]
pub struct Item {
    pub answer: usize,
    pub lesson: String,
    pub body: Body,
}

#[derive(Clone)]
pub enum Body {
    Paper { stem: Vec<Area>, figure: Vec<Area>, breaks: Vec<Option<String>>, choices: Vec<Vec<Area>>, notes: Vec<String> },
    Text { q: String, choices: Vec<String>, why: String },
}

impl From<PastQuestion> for Item {
    fn from(q: PastQuestion) -> Self {
        Item { answer: q.answer, lesson: q.lesson, body: Body::Paper { stem: q.stem, figure: q.figure, breaks: q.breaks, choices: q.choices, notes: q.notes } }
    }
}

/// 레슨 문제 하나와 보기를 놓을 순서. 저장했다가 같은 문제를 다시 만든다
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Pick {
    pub lesson: String,
    pub index: usize,
    pub order: [usize; CHOICES],
}

impl Pick {
    /// 레슨이 바뀌어 문제가 없어졌으면 None
    pub fn item(&self, lessons: &[Lesson]) -> Option<Item> {
        let quiz = lessons.iter().find(|l| l.id == self.lesson)?.quiz.get(self.index)?;
        let choices = self.order.iter().map(|&i| quiz.choices.get(i).cloned()).collect::<Option<Vec<_>>>()?;
        let answer = self.order.iter().position(|&i| i == quiz.answer)? + 1;
        Some(Item { answer, lesson: self.lesson.clone(), body: Body::Text { q: quiz.q.clone(), choices, why: quiz.why.clone() } })
    }
}

/// 과목 하나의 문제 전부. random 은 0 이상 1 미만의 수를 준다.
/// 레슨마다 한 문제씩 먼저 놓아, 앞에서부터 뽑으면 여러 레슨이 고르게 나온다
pub fn deck(subject: &Subject, courses: &[Course], lessons: &[Lesson], random: &mut impl FnMut() -> f64) -> Vec<Pick> {
    let mut rounds: Vec<Vec<Pick>> = Vec::new();
    let entries = courses.iter().filter(|c| subject.courses.contains(&c.title)).flat_map(|c| &c.lessons);
    for lesson in entries.filter_map(|e| lessons.iter().find(|l| l.id == e.id)) {
        let mut turns: Vec<usize> = (0..lesson.quiz.len()).collect();
        shuffle(&mut turns, random);
        for (round, index) in turns.into_iter().enumerate() {
            let mut order = std::array::from_fn(|i| i);
            shuffle(&mut order, random);
            if rounds.len() == round { rounds.push(Vec::new()); }
            rounds[round].push(Pick { lesson: lesson.id.clone(), index, order });
        }
    }
    for round in &mut rounds { shuffle(round, random); }
    rounds.concat()
}

/// 실전 모의고사 한 회. 문제가 모자란 과목이 있으면 None
pub fn draw(format: &Format, courses: &[Course], lessons: &[Lesson], random: &mut impl FnMut() -> f64) -> Option<Vec<Pick>> {
    let mut picks = Vec::new();
    for subject in &format.subjects {
        let mut deck = deck(subject, courses, lessons, random);
        if deck.len() < format.per_subject { return None; }
        deck.truncate(format.per_subject);
        picks.append(&mut deck);
    }
    Some(picks)
}

pub fn shuffle<T>(list: &mut [T], random: &mut impl FnMut() -> f64) {
    for i in (1..list.len()).rev() {
        list.swap(i, (random() * (i + 1) as f64) as usize);
    }
}

/// 푸는 중이거나 제출한 답안. 브라우저에 저장한다
#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Run {
    /// 1부터 센 보기 번호. 답하지 않았으면 None
    pub answers: Vec<Option<usize>>,
    pub flags: Vec<bool>,
    pub current: usize,
    pub left_ms: f64,
    pub done: bool,
    /// 제출한 뒤에 풀어 본 문제와 고른 보기. 점수에는 넣지 않는다
    #[serde(default)]
    pub tried: BTreeMap<usize, usize>,
    /// 모의고사에서 뽑은 문제. 기출문제는 비어 있다
    #[serde(default)]
    pub picks: Vec<Pick>,
}

impl Run {
    pub fn new(format: &Format, picks: Vec<Pick>) -> Self {
        let n = format.questions();
        Run { answers: vec![None; n], flags: vec![false; n], current: 0, left_ms: f64::from(format.minutes) * 60_000.0, done: false, tried: BTreeMap::new(), picks }
    }

    /// 저장된 답안이 지금 시험에 맞는지. 문제 수가 바뀌었거나 값이 망가졌으면 쓰지 않는다
    pub fn fits(&self, format: &Format) -> bool {
        let n = format.questions();
        self.answers.len() == n && self.flags.len() == n && self.current < n
            && self.answers.iter().flatten().all(|a| (1..=CHOICES).contains(a))
    }

    pub fn answered(&self) -> usize {
        self.answers.iter().flatten().count()
    }

    /// 고른 답. 제출한 뒤에 풀어 본 답도 포함한다
    pub fn picked(&self, i: usize) -> Option<usize> {
        self.answers[i].or_else(|| self.tried.get(&i).copied())
    }

    /// 정답과 해설을 보여 줄 문제인지. 안 푼 문제는 풀어 볼 때까지 가린다
    pub fn shown(&self, i: usize) -> bool {
        self.done && self.picked(i).is_some()
    }

    /// 풀 때는 같은 답을 다시 누르면 지운다. 제출한 뒤에는 안 푼 문제만 한 번 풀어 볼 수 있다
    pub fn pick(&mut self, choice: usize) {
        let i = self.current;
        if !self.done {
            self.answers[i] = (self.answers[i] != Some(choice)).then_some(choice);
        } else if self.picked(i).is_none() {
            self.tried.insert(i, choice);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Verdict {
    Pass,
    /// 과락은 없지만 평균이 모자람
    Low,
    /// 과락한 과목이 있음
    Floor,
}

#[derive(Clone, PartialEq)]
pub struct Report {
    /// 과목마다 맞힌 문제 수
    pub right: Vec<usize>,
    pub points: Vec<f64>,
    pub average: f64,
    pub verdict: Verdict,
}

/// 과목마다 100점 만점으로 채점한다
pub fn grade(key: &[usize], format: &Format, answers: &[Option<usize>]) -> Report {
    let right: Vec<usize> = (0..format.subjects.len()).map(|s| {
        let range = s * format.per_subject..(s + 1) * format.per_subject;
        range.filter(|&i| answers[i] == Some(key[i])).count()
    }).collect();
    let points: Vec<f64> = right.iter().map(|&n| n as f64 * 100.0 / format.per_subject as f64).collect();
    let average = points.iter().sum::<f64>() / points.len() as f64;
    let verdict = if points.iter().any(|&p| p < PASS_SUBJECT) {
        Verdict::Floor
    } else if average < PASS_AVERAGE {
        Verdict::Low
    } else {
        Verdict::Pass
    };
    Report { right, points, average, verdict }
}

pub fn load_words(lang: Lang) -> Words {
    parse(UI, lang)
}

pub fn load_format(exam: &str, lang: Lang) -> Option<Format> {
    parse::<Vec<Format>>(FORMATS, lang).into_iter().find(|f| f.exam == exam)
}

pub fn load_sets(lang: Lang) -> Vec<PastSet> {
    SETS.iter().map(|s| parse(s, lang)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{has_korean, lessons_of, load_exams};
    use std::collections::HashSet;

    #[test]
    fn english_words_have_no_korean() {
        for json in [UI, FORMATS] {
            let text = parse::<serde_json::Value>(json, Lang::En).to_string();
            assert!(!has_korean(&text), "번역 안 된 글자가 있음: {text}");
        }
    }

    #[test]
    fn every_course_belongs_to_one_subject() {
        for lang in [Lang::En, Lang::Ko] {
            load_words(lang);
            for exam in load_exams(lang) {
                let format = load_format(&exam.id, lang).expect("formats.json 에 없는 시험");
                let mut listed: Vec<_> = format.subjects.into_iter().flat_map(|s| s.courses).collect();
                let mut titles: Vec<_> = exam.courses.into_iter().map(|c| c.title).collect();
                listed.sort();
                titles.sort();
                assert_eq!(listed, titles, "{}: 과목과 코스가 맞지 않음", exam.id);
            }
        }
    }

    #[test]
    fn sets_are_consistent() {
        let exams = load_exams(Lang::Ko);
        for set in load_sets(Lang::En).into_iter().chain(load_sets(Lang::Ko)) {
            let exam = exams.iter().find(|e| e.id == set.exam).expect("course.json 에 없는 시험");
            let format = load_format(&set.exam, Lang::Ko).unwrap();
            assert_eq!(set.questions.len(), format.questions(), "{}: 문제 수", set.id);
            assert!(std::fs::read(&set.pdf.file).expect("PDF 파일이 없음").starts_with(b"%PDF"), "{}: PDF가 아님", set.id);
            for (i, q) in set.questions.iter().enumerate() {
                let at = format!("{} {}번", set.id, i + 1);
                assert!((1..=CHOICES).contains(&q.answer), "{at}: 정답 번호");
                assert_eq!((q.choices.len(), q.notes.len()), (CHOICES, CHOICES), "{at}: 보기와 해설의 수");
                assert!(q.notes.iter().all(|n| !n.is_empty()), "{at}: 빈 해설");
                assert_eq!(q.breaks.len(), CHOICES + 1, "{at}: 문제와 보기의 줄바꿈");
                assert!(q.breaks[0].is_some() && q.breaks.iter().flatten().flat_map(|b| b.chars()).all(|c| c == '+' || c == ' '), "{at}: 줄바꿈 기호");
                assert!(exam.has(&q.lesson), "{at}: 없는 레슨 {}", q.lesson);
                for part in q.choices.iter().chain([&q.stem]) {
                    assert!(!part.is_empty(), "{at}: 위치가 없음");
                    assert!(part.iter().all(|a| a[0] >= 1.0 && a[0] <= set.pdf.pages as f64 && a[3] > 5.0 && a[4] > 5.0), "{at}: 잘못된 영역");
                }
            }
        }
    }

    /// 시험마다 같은 값을 내는 난수
    fn random(mut seed: u64) -> impl FnMut() -> f64 {
        move || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as f64 / (1u64 << 31) as f64
        }
    }

    #[test]
    fn drawn_exam_is_fair() {
        let exam = load_exams(Lang::Ko).into_iter().find(|e| e.id == "industrial").unwrap();
        let format = load_format("industrial", Lang::Ko).unwrap();
        let lessons = lessons_of(&exam, Lang::Ko);
        let mut positions = [0; CHOICES];
        for seed in 0..50 {
            let picks = draw(&format, &exam.courses, &lessons, &mut random(seed)).expect("문제가 모자람");
            assert_eq!(picks.len(), format.questions());
            assert_eq!(picks.iter().map(|p| &p.lesson).collect::<HashSet<_>>().len(), picks.len(), "한 레슨에서 두 문제가 나옴");
            for (i, pick) in picks.iter().enumerate() {
                let subject = &format.subjects[i / format.per_subject];
                assert!(exam.courses.iter().any(|c| subject.courses.contains(&c.title) && c.lessons.iter().any(|l| l.id == pick.lesson)));
                let item = pick.item(&lessons).unwrap();
                let quiz = &lessons.iter().find(|l| l.id == pick.lesson).unwrap().quiz[pick.index];
                let Body::Text { choices, .. } = item.body else { panic!("레슨 문제가 아님") };
                assert_eq!(choices[item.answer - 1], quiz.choices[quiz.answer], "보기를 섞은 뒤 정답이 달라짐");
                positions[item.answer - 1] += 1;
            }
        }
        assert!(positions.iter().all(|n| (600..900).contains(n)), "정답 번호가 한쪽에 몰림: {positions:?}");
    }

    #[test]
    fn grading_follows_the_pass_rules() {
        let format = load_format("industrial", Lang::Ko).unwrap();
        let key: Vec<usize> = (0..60).map(|i| i % CHOICES + 1).collect();
        for (right, average, verdict) in [
            ([20, 20, 20], 100.0, Verdict::Pass),
            ([12, 12, 12], 60.0, Verdict::Pass),
            ([8, 8, 20], 60.0, Verdict::Pass),
            ([12, 12, 11], 175.0 / 3.0, Verdict::Low),
            ([7, 20, 20], 235.0 / 3.0, Verdict::Floor),
            ([0, 0, 0], 0.0, Verdict::Floor),
        ] {
            // 과목마다 앞에서부터 right개를 맞힌 답안
            let answers: Vec<_> = key.iter().enumerate().map(|(i, &a)| (i % 20 < right[i / 20]).then_some(a)).collect();
            let report = grade(&key, &format, &answers);
            assert_eq!((report.right, report.average, report.verdict), (right.to_vec(), average, verdict));
        }
    }

    #[test]
    fn blank_questions_stay_hidden_until_tried() {
        let format = load_format("industrial", Lang::Ko).unwrap();
        let mut run = Run::new(&format, vec![]);
        run.pick(2);
        assert!(!run.shown(0), "제출하기 전에 정답이 보임");
        run.done = true;
        run.pick(3);
        assert_eq!((run.answers[0], run.shown(0), run.shown(1)), (Some(2), true, false));
        run.current = 1;
        run.pick(4);
        run.pick(1);
        assert_eq!((run.answers[1], run.picked(1), run.shown(1)), (None, Some(4), true), "풀어 본 답이 점수에 들어가거나 바뀜");
    }

    #[test]
    fn broken_runs_are_dropped() {
        let format = load_format("industrial", Lang::Ko).unwrap();
        let run = Run::new(&format, vec![]);
        assert!(run.fits(&format));
        assert!(!Run { current: 60, ..run.clone() }.fits(&format));
        assert!(!Run { answers: vec![Some(5); 60], ..run.clone() }.fits(&format));
        assert!(!Run { flags: vec![], ..run }.fits(&format));
    }
}
