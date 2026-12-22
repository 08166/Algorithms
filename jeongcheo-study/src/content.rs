//! lessons/ 의 JSON을 읽어 고른 언어의 내용으로 만든다

use crate::model::{Course, Lesson, Ui};
use serde::de::DeserializeOwned;
use serde_json::Value;

#[derive(Clone, Copy, PartialEq)]
pub enum Lang {
    En,
    Ko,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ko => "ko",
        }
    }
}

/// 레슨을 추가할 때는 JSON을 만들고 여기에 한 줄만 더한다
const FILES: &[&str] = &[
    include_str!("../lessons/os-concepts.json"),
    include_str!("../lessons/raid.json"),
    include_str!("../lessons/process-state.json"),
    include_str!("../lessons/threads.json"),
    include_str!("../lessons/synchronization.json"),
    include_str!("../lessons/deadlock.json"),
    include_str!("../lessons/cpu-scheduling.json"),
    include_str!("../lessons/scheduling-queues.json"),
    include_str!("../lessons/unix-structure.json"),
    include_str!("../lessons/os-commands.json"),
    include_str!("../lessons/memory-management.json"),
    include_str!("../lessons/virtual-memory.json"),
    include_str!("../lessons/page-replacement.json"),
    include_str!("../lessons/locality-thrashing.json"),
    include_str!("../lessons/data-communication.json"),
    include_str!("../lessons/network-overview.json"),
    include_str!("../lessons/media-access.json"),
    include_str!("../lessons/network-devices.json"),
    include_str!("../lessons/switching.json"),
    include_str!("../lessons/osi-layers.json"),
    include_str!("../lessons/error-control.json"),
    include_str!("../lessons/tcp-ip.json"),
    include_str!("../lessons/ip-addressing.json"),
    include_str!("../lessons/routing.json"),
    include_str!("../lessons/traffic-control.json"),
    include_str!("../lessons/disk-scheduling.json"),
    include_str!("../lessons/dev-environment.json"),
    include_str!("../lessons/transaction.json"),
];

/// JSON 안의 {"en": "...", "ko": "..."} 를 고른 언어의 문자열로 바꾼다
fn localize(value: Value, lang: Lang) -> Value {
    match value {
        Value::Object(mut map) if map.len() == 2 && map.contains_key("en") && map.contains_key("ko") => {
            map.remove(lang.code()).unwrap_or_default()
        }
        Value::Object(map) => map.into_iter().map(|(k, v)| (k, localize(v, lang))).collect(),
        Value::Array(list) => list.into_iter().map(|v| localize(v, lang)).collect(),
        other => other,
    }
}

fn parse<T: DeserializeOwned>(json: &str, lang: Lang) -> T {
    let value = serde_json::from_str(json).expect("JSON 문법 오류");
    serde_json::from_value(localize(value, lang)).expect("JSON 형식 오류")
}

pub fn load_lessons(lang: Lang) -> Vec<Lesson> {
    FILES.iter().map(|s| parse(s, lang)).collect()
}

const COURSE: &str = include_str!("../lessons/course.json");
const UI: &str = include_str!("../lessons/ui.json");

pub fn load_courses(lang: Lang) -> Vec<Course> {
    parse(COURSE, lang)
}

pub fn load_ui(lang: Lang) -> Ui {
    parse(UI, lang)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 영어 화면에 번역하지 않은 한글이 남아 있는지 검사한다
    #[test]
    fn english_has_no_korean() {
        for json in FILES.iter().chain([&COURSE, &UI]) {
            let text = localize(serde_json::from_str(json).unwrap(), Lang::En).to_string();
            let left: String = text.chars().filter(|c| ('가'..='힣').contains(c)).collect();
            assert!(left.is_empty(), "번역 안 된 글자: {left}");
        }
    }

    /// JSON의 오타(없는 블록, 토큰, 지표 id, 범위를 벗어난 번호)를 잡아낸다
    #[test]
    fn lessons_are_consistent() {
        load_ui(Lang::En);
        load_ui(Lang::Ko);
        let courses = load_courses(Lang::Ko);
        for l in load_lessons(Lang::En).into_iter().chain(load_lessons(Lang::Ko)) {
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
