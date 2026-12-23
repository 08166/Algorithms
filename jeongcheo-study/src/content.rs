//! lessons/ 의 JSON을 읽어 고른 언어의 내용으로 만든다

use crate::model::{Color, Course, Entry, Exam, Lesson, Ui};
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::Value;
use std::collections::HashMap;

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
    include_str!("../lessons/design-modeling.json"),
    include_str!("../lessons/structured-analysis.json"),
    include_str!("../lessons/module-coupling.json"),
    include_str!("../lessons/module-cohesion.json"),
    include_str!("../lessons/software-reuse.json"),
    include_str!("../lessons/software-architecture.json"),
    include_str!("../lessons/architecture-patterns.json"),
    include_str!("../lessons/architecture-patterns-2.json"),
    include_str!("../lessons/oop-basics.json"),
    include_str!("../lessons/oop-features.json"),
    include_str!("../lessons/overloading-overriding.json"),
    include_str!("../lessons/solid-principles.json"),
    include_str!("../lessons/oo-methodology.json"),
    include_str!("../lessons/design-pattern.json"),
    include_str!("../lessons/creational-patterns.json"),
    include_str!("../lessons/structural-patterns.json"),
    include_str!("../lessons/behavioral-patterns.json"),
    include_str!("../lessons/behavioral-patterns-2.json"),
    include_str!("../lessons/requirements.json"),
    include_str!("../lessons/requirements-validation.json"),
    include_str!("../lessons/uml.json"),
    include_str!("../lessons/uml-diagrams.json"),
    include_str!("../lessons/class-usecase-diagram.json"),
    include_str!("../lessons/uml-relationships.json"),
    include_str!("../lessons/unit-module.json"),
    include_str!("../lessons/ide-build-tools.json"),
    include_str!("../lessons/cloud-services.json"),
    include_str!("../lessons/configuration-management.json"),
    include_str!("../lessons/version-control.json"),
    include_str!("../lessons/git-svn-commands.json"),
    include_str!("../lessons/test-basics.json"),
    include_str!("../lessons/test-case-oracle.json"),
    include_str!("../lessons/software-test.json"),
    include_str!("../lessons/test-classification.json"),
    include_str!("../lessons/white-box-test.json"),
    include_str!("../lessons/black-box-test.json"),
    include_str!("../lessons/test-coverage.json"),
    include_str!("../lessons/integration-test.json"),
    include_str!("../lessons/test-automation.json"),
    include_str!("../lessons/app-performance.json"),
    include_str!("../lessons/algorithm-design.json"),
    include_str!("../lessons/time-complexity.json"),
    include_str!("../lessons/clean-code.json"),
    include_str!("../lessons/code-analysis.json"),
    include_str!("../lessons/ui-analysis.json"),
    include_str!("../lessons/ui-principles.json"),
    include_str!("../lessons/ui-types.json"),
    include_str!("../lessons/ui-design.json"),
    include_str!("../lessons/source-verification.json"),
    include_str!("../lessons/c-basics.json"),
    include_str!("../lessons/c-data-types.json"),
    include_str!("../lessons/storage-class.json"),
    include_str!("../lessons/format-escape.json"),
    include_str!("../lessons/regular-expression.json"),
    include_str!("../lessons/c-library.json"),
    include_str!("../lessons/string-functions.json"),
    include_str!("../lessons/memory-allocation.json"),
    include_str!("../lessons/operator-precedence.json"),
    include_str!("../lessons/bit-logic-operators.json"),
    include_str!("../lessons/assignment-increment.json"),
    include_str!("../lessons/array.json"),
    include_str!("../lessons/pointer.json"),
    include_str!("../lessons/structure.json"),
    include_str!("../lessons/java-basics.json"),
    include_str!("../lessons/java-operators.json"),
    include_str!("../lessons/java-streams.json"),
    include_str!("../lessons/java-data-types.json"),
    include_str!("../lessons/java-arrays.json"),
    include_str!("../lessons/java-strings.json"),
    include_str!("../lessons/java-main.json"),
    include_str!("../lessons/java-class.json"),
    include_str!("../lessons/java-abstract-class.json"),
    include_str!("../lessons/java-inheritance.json"),
    include_str!("../lessons/java-exceptions.json"),
    include_str!("../lessons/java-casting.json"),
    include_str!("../lessons/java-threads.json"),
    include_str!("../lessons/script-languages.json"),
    include_str!("../lessons/python-basics.json"),
    include_str!("../lessons/python-library.json"),
    include_str!("../lessons/python-data-types.json"),
    include_str!("../lessons/python-list.json"),
    include_str!("../lessons/python-dict.json"),
    include_str!("../lessons/python-set.json"),
    include_str!("../lessons/python-tuple.json"),
    include_str!("../lessons/python-strings.json"),
    include_str!("../lessons/python-methods.json"),
    include_str!("../lessons/python-functions.json"),
    include_str!("../lessons/python-control.json"),
    include_str!("../lessons/python-map-split.json"),
    include_str!("../lessons/python-scope.json"),
    include_str!("../lessons/python-generators.json"),
    include_str!("../lessons/if-statement.json"),
    include_str!("../lessons/ternary-switch.json"),
    include_str!("../lessons/for-loop.json"),
    include_str!("../lessons/while-loop.json"),
    include_str!("../lessons/os-dev-environment.json"),
    include_str!("../lessons/installation-report.json"),
    include_str!("../lessons/development-tools.json"),
    include_str!("../lessons/development-infrastructure.json"),
    include_str!("../lessons/framework-ioc.json"),
    include_str!("../lessons/test-specification.json"),
    include_str!("../lessons/web-client-server.json"),
    include_str!("../lessons/html-structure.json"),
    include_str!("../lessons/html-tags.json"),
    include_str!("../lessons/html-form-layout.json"),
    include_str!("../lessons/css-selectors.json"),
    include_str!("../lessons/css-text-background.json"),
    include_str!("../lessons/css-box-model.json"),
    include_str!("../lessons/css-position-display.json"),
    include_str!("../lessons/javascript-basics.json"),
    include_str!("../lessons/javascript-functions.json"),
    include_str!("../lessons/dom.json"),
    include_str!("../lessons/dom-events.json"),
    include_str!("../lessons/dhtml-xml-location.json"),
    include_str!("../lessons/secure-coding.json"),
    include_str!("../lessons/secure-os.json"),
    include_str!("../lessons/security-triad.json"),
    include_str!("../lessons/encryption.json"),
    include_str!("../lessons/symmetric-key.json"),
    include_str!("../lessons/public-key.json"),
    include_str!("../lessons/hash-function.json"),
    include_str!("../lessons/interface-requirements.json"),
    include_str!("../lessons/interface-analysis.json"),
    include_str!("../lessons/interface-verification.json"),
    include_str!("../lessons/interface-identification.json"),
    include_str!("../lessons/interface-message.json"),
    include_str!("../lessons/interface-linkage.json"),
    include_str!("../lessons/interface-processing.json"),
    include_str!("../lessons/interface-errors.json"),
    include_str!("../lessons/interface-design-docs.json"),
    include_str!("../lessons/middleware.json"),
    include_str!("../lessons/middleware-types.json"),
    include_str!("../lessons/disk-scheduling.json"),
    include_str!("../lessons/dev-environment.json"),
    include_str!("../lessons/data-information.json"),
    include_str!("../lessons/information-systems.json"),
    include_str!("../lessons/database-concept.json"),
    include_str!("../lessons/database-components.json"),
    include_str!("../lessons/dbms.json"),
    include_str!("../lessons/dbms-functions.json"),
    include_str!("../lessons/data-warehouse.json"),
    include_str!("../lessons/olap-oltp.json"),
    include_str!("../lessons/big-data.json"),
    include_str!("../lessons/data-mining.json"),
    include_str!("../lessons/hadoop.json"),
    include_str!("../lessons/database-schema.json"),
    include_str!("../lessons/ddl-dml-dcl.json"),
    include_str!("../lessons/database-design.json"),
    include_str!("../lessons/conceptual-logical-design.json"),
    include_str!("../lessons/physical-design.json"),
    include_str!("../lessons/data-model.json"),
    include_str!("../lessons/er-elements.json"),
    include_str!("../lessons/logical-models.json"),
    include_str!("../lessons/relation.json"),
    include_str!("../lessons/keys.json"),
    include_str!("../lessons/integrity.json"),
    include_str!("../lessons/anomalies.json"),
    include_str!("../lessons/change-data-capture.json"),
    include_str!("../lessons/functional-dependency.json"),
    include_str!("../lessons/normalization.json"),
    include_str!("../lessons/higher-normal-forms.json"),
    include_str!("../lessons/denormalization.json"),
    include_str!("../lessons/partitioning.json"),
    include_str!("../lessons/clustering-ha.json"),
    include_str!("../lessons/relational-algebra.json"),
    include_str!("../lessons/set-operations.json"),
    include_str!("../lessons/relational-calculus.json"),
    include_str!("../lessons/create-table.json"),
    include_str!("../lessons/alter-drop.json"),
    include_str!("../lessons/select-query.json"),
    include_str!("../lessons/group-having.json"),
    include_str!("../lessons/subquery.json"),
    include_str!("../lessons/insert-update-delete.json"),
    include_str!("../lessons/join.json"),
    include_str!("../lessons/nosql.json"),
    include_str!("../lessons/procedural-sql.json"),
    include_str!("../lessons/trigger.json"),
    include_str!("../lessons/grant-revoke.json"),
    include_str!("../lessons/view.json"),
    include_str!("../lessons/system-catalog.json"),
    include_str!("../lessons/index.json"),
    include_str!("../lessons/clustered-index.json"),
    include_str!("../lessons/tcl.json"),
    include_str!("../lessons/transaction-states.json"),
    include_str!("../lessons/isolation-levels.json"),
    include_str!("../lessons/concurrency-control.json"),
    include_str!("../lessons/locking.json"),
    include_str!("../lessons/timestamp-occ-mvcc.json"),
    include_str!("../lessons/recovery.json"),
    include_str!("../lessons/database-security.json"),
    include_str!("../lessons/distributed-database.json"),
    include_str!("../lessons/distributed-models.json"),
    include_str!("../lessons/array-linked-list.json"),
    include_str!("../lessons/stack.json"),
    include_str!("../lessons/queue-deque.json"),
    include_str!("../lessons/tree.json"),
    include_str!("../lessons/binary-tree.json"),
    include_str!("../lessons/expression-notation.json"),
    include_str!("../lessons/graph.json"),
    include_str!("../lessons/graph-representation.json"),
    include_str!("../lessons/sorting-overview.json"),
    include_str!("../lessons/bubble-sort.json"),
    include_str!("../lessons/selection-sort.json"),
    include_str!("../lessons/insertion-sort.json"),
    include_str!("../lessons/quick-merge-sort.json"),
    include_str!("../lessons/heap-radix-sort.json"),
    include_str!("../lessons/linear-binary-search.json"),
    include_str!("../lessons/other-search.json"),
    include_str!("../lessons/hashing.json"),
    include_str!("../lessons/hash-collision.json"),
    include_str!("../lessons/b-tree.json"),
    include_str!("../lessons/static-dynamic-index.json"),
    include_str!("../lessons/file-organization.json"),
    include_str!("../lessons/isam.json"),
    include_str!("../lessons/transaction.json"),
    include_str!("../lessons/recursion.json"),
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

pub fn parse<T: DeserializeOwned>(json: &str, lang: Lang) -> T {
    let value = serde_json::from_str(json).expect("JSON 문법 오류");
    serde_json::from_value(localize(value, lang)).expect("JSON 형식 오류")
}

fn load_lessons(lang: Lang) -> Vec<Lesson> {
    FILES.iter().map(|s| parse(s, lang)).collect()
}

/// 시험의 과목 순서대로 놓은 레슨. 아직 만들지 않은 레슨은 빠진다
pub fn lessons_of(exam: &Exam, lang: Lang) -> Vec<Lesson> {
    let all = load_lessons(lang);
    exam.entries().filter_map(|e| all.iter().find(|l| l.id == e.id).cloned()).collect()
}

const COURSE: &str = include_str!("../lessons/course.json");
const UI: &str = include_str!("../lessons/ui.json");

/// course.json 의 모양. 레슨 이름은 titles 에 한 번만 적고, 시험에는 id만 순서대로 적는다
#[derive(Deserialize)]
struct CourseFile {
    titles: HashMap<String, String>,
    exams: Vec<ExamFile>,
}

#[derive(Deserialize)]
struct ExamFile {
    id: String,
    name: String,
    courses: Vec<Folder>,
}

#[derive(Deserialize)]
struct Folder {
    title: String,
    color: Color,
    lessons: Vec<String>,
}

pub fn load_exams(lang: Lang) -> Vec<Exam> {
    let CourseFile { titles, exams } = parse(COURSE, lang);
    let entry = |id: String| Entry { title: titles.get(&id).expect("titles 에 없는 레슨 id").clone(), id };
    let course = |f: Folder| Course { title: f.title, color: f.color, lessons: f.lessons.into_iter().map(entry).collect() };
    exams.into_iter().map(|e| Exam { id: e.id, name: e.name, courses: e.courses.into_iter().map(course).collect() }).collect()
}

pub fn load_ui(lang: Lang) -> Ui {
    parse(UI, lang)
}

#[cfg(test)]
pub fn has_korean(text: &str) -> bool {
    text.chars().any(|c| ('가'..='힣').contains(&c))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 영어 화면에 번역하지 않은 한글이 남아 있는지 검사한다
    #[test]
    fn english_has_no_korean() {
        for json in FILES.iter().chain([&COURSE, &UI]) {
            let text = localize(serde_json::from_str(json).unwrap(), Lang::En).to_string();
            assert!(!has_korean(&text), "번역 안 된 글자가 있음: {text}");
        }
    }

    /// JSON의 오타(없는 블록, 토큰, 지표 id, 범위를 벗어난 번호)를 잡아낸다
    #[test]
    fn lessons_are_consistent() {
        load_ui(Lang::En);
        load_ui(Lang::Ko);
        let exams = load_exams(Lang::Ko);
        for exam in &exams {
            for e in exam.entries() {
                let listed = exam.entries().filter(|x| x.id == e.id).count();
                assert_eq!(listed, 1, "{} {}: 한 시험에 한 번만 있어야 함", exam.id, e.id);
            }
        }
        for l in load_lessons(Lang::En).into_iter().chain(load_lessons(Lang::Ko)) {
            assert!(exams.iter().any(|e| e.has(&l.id)), "{}: course.json 에 없음", l.id);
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
                    for t in f.labels.keys() {
                        assert!(f.at.contains_key(t), "{at}: 글자를 바꿀 토큰 {t} 이 장면에 없음");
                    }
                    for m in f.metrics.keys() {
                        assert!(l.metrics.iter().any(|x| &x.id == m), "{at}: 지표 {m} 없음");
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
