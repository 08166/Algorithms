//! 모의고사의 형식과 채점. 화면이나 브라우저를 알지 못한다

use crate::content::{parse, Lang};
use serde::{Deserialize, Serialize};

const UI: &str = include_str!("../exams/ui.json");
const FORMATS: &str = include_str!("../exams/formats.json");

/// 문제를 추가할 때는 exams/ 에 JSON과 PDF를 넣고 여기에 한 줄만 더한다
const SETS: &[&str] = &[include_str!("../exams/industrial-2027-12-12.json")];

pub const CHOICES: usize = 4;
const PASS_AVERAGE: f64 = 60.0;
const PASS_SUBJECT: f64 = 40.0;

/// 모의고사 화면의 문구. exams/ui.json 에 있다
#[derive(Deserialize, Clone)]
pub struct Words {
    pub format: String,
    pub none: String,
    pub open: String,
    pub resume: String,
    pub finished: String,
    pub back: String,
    pub source: String,
    pub original: String,
    pub not_real: String,
    pub about: Vec<String>,
    pub start: String,
    pub time: String,
    pub answered: String,
    pub submit: String,
    pub sheet: String,
    pub close: String,
    pub flag: String,
    pub previous: String,
    pub next: String,
    pub question: String,
    pub number: String,
    pub choice: String,
    pub pages: String,
    pub columns: String,
    pub zoom: String,
    pub hidden_key: String,
    pub loading: String,
    pub failed: String,
    pub confirm: String,
    pub confirm_left: String,
    pub keep: String,
    pub time_up: String,
    pub pass: String,
    pub low: String,
    pub floor: String,
    pub average: String,
    pub points: String,
    pub correct: String,
    pub wrong: String,
    pub blank: String,
    pub your_answer: String,
    pub right_answer: String,
    pub lesson: String,
    pub only_wrong: String,
    pub again: String,
    pub again_confirm: String,
}

/// 시험마다 다른 과목과 시간
#[derive(Deserialize, Clone)]
pub struct Format {
    pub exam: String,
    pub minutes: u32,
    pub per_subject: usize,
    pub subjects: Vec<String>,
}

impl Format {
    pub fn questions(&self) -> usize {
        self.per_subject * self.subjects.len()
    }
}

/// 문제지 하나. 문제는 원본 PDF에만 있고, 여기에는 답과 해설과 PDF 안의 위치만 적는다
#[derive(Deserialize, Clone)]
pub struct MockSet {
    pub id: String,
    pub exam: String,
    pub name: String,
    pub pdf: String,
    pub pages: usize,
    pub source: Source,
    pub paper: Paper,
    pub questions: Vec<Question>,
}

#[derive(Deserialize, Clone)]
pub struct Source {
    pub name: String,
    pub url: String,
}

/// PDF 안의 영역: 왼쪽, 위, 너비, 높이. 단위는 포인트
pub type Area = [f64; 4];

#[derive(Deserialize, Clone)]
pub struct Paper {
    pub size: [f64; 2],
    /// 한 쪽을 나눈 단. 크게 볼 때는 단 하나가 화면 너비를 채운다
    pub columns: Vec<Area>,
    pub key: AnswerKey,
}

/// 문제지에 인쇄된 정답표의 자리. 제출하기 전에는 가린다
#[derive(Deserialize, Clone)]
pub struct AnswerKey {
    pub page: usize,
    #[serde(rename = "box")]
    pub area: Area,
}

#[derive(Deserialize, Clone)]
pub struct Question {
    /// 1부터 센 정답 번호
    pub answer: usize,
    pub lesson: String,
    /// 문제가 시작하는 곳
    pub page: usize,
    pub column: usize,
    pub top: f64,
    /// 보기마다 맞거나 틀린 이유
    pub notes: Vec<String>,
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
}

impl Run {
    pub fn new(format: &Format) -> Self {
        let n = format.questions();
        Run { answers: vec![None; n], flags: vec![false; n], current: 0, left_ms: f64::from(format.minutes) * 60_000.0, done: false }
    }

    /// 저장된 답안이 지금 문제지에 맞는지. 문제 수가 바뀌었거나 값이 망가졌으면 쓰지 않는다
    pub fn fits(&self, set: &MockSet) -> bool {
        let n = set.questions.len();
        self.answers.len() == n && self.flags.len() == n && self.current < n
            && self.answers.iter().flatten().all(|a| (1..=CHOICES).contains(a))
    }

    pub fn answered(&self) -> usize {
        self.answers.iter().flatten().count()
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
pub fn grade(set: &MockSet, format: &Format, answers: &[Option<usize>]) -> Report {
    let right: Vec<usize> = (0..format.subjects.len()).map(|s| {
        let range = s * format.per_subject..(s + 1) * format.per_subject;
        range.filter(|&i| answers[i] == Some(set.questions[i].answer)).count()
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

pub fn load_sets(lang: Lang) -> Vec<MockSet> {
    SETS.iter().map(|s| parse(s, lang)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{has_korean, load_exams};

    #[test]
    fn english_words_have_no_korean() {
        for json in [UI, FORMATS] {
            let text = parse::<serde_json::Value>(json, Lang::En).to_string();
            assert!(!has_korean(&text), "번역 안 된 글자가 있음: {text}");
        }
    }

    #[test]
    fn sets_are_consistent() {
        load_words(Lang::En);
        load_words(Lang::Ko);
        let exams = load_exams(Lang::Ko);
        for set in load_sets(Lang::En).into_iter().chain(load_sets(Lang::Ko)) {
            let exam = exams.iter().find(|e| e.id == set.exam).expect("course.json 에 없는 시험");
            let format = load_format(&set.exam, Lang::Ko).expect("formats.json 에 없는 시험");
            assert_eq!(set.questions.len(), format.questions(), "{}: 문제 수", set.id);
            assert!(set.paper.key.page <= set.pages, "{}: 정답표의 쪽", set.id);
            assert!(std::fs::read(&set.pdf).expect("PDF 파일이 없음").starts_with(b"%PDF"), "{}: PDF가 아님", set.id);
            let mut before = (0, 0, 0.0);
            for (i, q) in set.questions.iter().enumerate() {
                let at = format!("{} {}번", set.id, i + 1);
                assert!((1..=CHOICES).contains(&q.answer), "{at}: 정답 번호");
                assert_eq!(q.notes.len(), CHOICES, "{at}: 보기마다 해설이 있어야 함");
                assert!(q.notes.iter().all(|n| !n.is_empty()), "{at}: 빈 해설");
                assert!(exam.has(&q.lesson), "{at}: 없는 레슨 {}", q.lesson);
                assert!(q.page <= set.pages, "{at}: 쪽");
                let [_, top, _, height] = set.paper.columns[q.column];
                assert!((top..top + height).contains(&q.top), "{at}: 단을 벗어난 위치");
                assert!((q.page, q.column, q.top) > before, "{at}: 위치의 순서");
                before = (q.page, q.column, q.top);
            }
        }
    }

    /// 과목마다 앞에서부터 n개를 맞힌 답안
    fn answers(set: &MockSet, right: [usize; 3]) -> Vec<Option<usize>> {
        set.questions.iter().enumerate().map(|(i, q)| (i % 20 < right[i / 20]).then_some(q.answer)).collect()
    }

    #[test]
    fn grading_follows_the_pass_rules() {
        let set = load_sets(Lang::Ko).remove(0);
        let format = load_format("industrial", Lang::Ko).unwrap();
        for (right, average, verdict) in [
            ([20, 20, 20], 100.0, Verdict::Pass),
            ([12, 12, 12], 60.0, Verdict::Pass),
            ([8, 8, 20], 60.0, Verdict::Pass),
            ([12, 12, 11], 175.0 / 3.0, Verdict::Low),
            ([7, 20, 20], 235.0 / 3.0, Verdict::Floor),
            ([0, 0, 0], 0.0, Verdict::Floor),
        ] {
            let report = grade(&set, &format, &answers(&set, right));
            assert_eq!((report.right, report.average, report.verdict), (right.to_vec(), average, verdict));
        }
    }

    #[test]
    fn broken_runs_are_dropped() {
        let set = load_sets(Lang::Ko).remove(0);
        let run = Run::new(&load_format("industrial", Lang::Ko).unwrap());
        assert!(run.fits(&set));
        assert!(!Run { current: 60, ..run.clone() }.fits(&set));
        assert!(!Run { answers: vec![Some(5); 60], ..run.clone() }.fits(&set));
        assert!(!Run { flags: vec![], ..run }.fits(&set));
    }
}
