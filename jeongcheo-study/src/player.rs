//! 단계 안의 장면을 시간에 맞춰 넘기고, 끝나면 처음부터 되풀이하는 재생기

use crate::{browser, model::{Frame, Lesson}};
use leptos::prelude::*;
use std::time::Duration;

/// 장면 하나를 보여 주는 시간
const FRAME_TIME: Duration = Duration::from_millis(1000);
/// 마지막 장면에서 머무는 시간. 지나면 처음부터 다시 재생한다
const REST_TIME: Duration = Duration::from_secs(3);
/// 처음 상태로 바꾸는 시간. 토큰이 흐려져 사라질 만큼이면 된다
const RESET_TIME: Duration = Duration::from_millis(400);

#[derive(Clone, Copy)]
pub struct Player {
    pub frame: Memo<Frame>,
    pub paused: ReadSignal<bool>,
    set_paused: WriteSignal<bool>,
    step: Memo<usize>,
    set_tick: WriteSignal<(usize, usize)>,
}

impl Player {
    /// tick은 (단계, 순서). 순서 0은 처음 상태로 바꾸는 중이고, 1부터가 이번 단계의 장면이다.
    pub fn new(lesson: StoredValue<Lesson>, step: Memo<usize>) -> Self {
        let (tick, set_tick) = signal((step.get_untracked(), 0));
        let (paused, set_paused) = signal(false);
        // 단계를 넘긴 직후에는 tick이 아직 이전 단계의 것이므로 순서 0으로 본다
        let now = Memo::new(move |_| {
            let (step, (of, order)) = (step.get(), tick.get());
            (step, if of == step { order } else { 0 })
        });
        Effect::new(move |_| {
            let (step, order) = now.get();
            let count = lesson.with_value(|l| l.steps[step].frames.len());
            let wait = if order == 0 {
                RESET_TIME
            } else if paused.get() {
                return;
            } else if order < count {
                FRAME_TIME
            } else if count > 1 && !browser::prefers_less_motion() {
                REST_TIME
            } else {
                return;
            };
            let next = if order < count { order + 1 } else { 0 };
            let timer = set_timeout_with_handle(move || set_tick.set((step, next)), wait);
            on_cleanup(move || { if let Ok(t) = timer { t.clear() } });
        });
        let frame = Memo::new(move |shown: Option<&Frame>| {
            let (step, order) = now.get();
            lesson.with_value(|l| {
                let frames = &l.steps[step].frames;
                if order == 0 { reset(frames, shown) } else { frames[order - 1].clone() }
            })
        });
        Self { frame, paused, set_paused, step, set_tick }
    }

    pub fn replay(&self) {
        self.set_paused.set(false);
        self.set_tick.set((self.step.get_untracked(), 0));
    }

    pub fn toggle(&self) {
        self.set_paused.update(|p| *p = !*p);
    }
}

/// 처음 상태로 바꾸는 장면. 저장된 토큰이 거꾸로 되돌아가는 것처럼 보이지 않게,
/// 첫 장면과 자리가 같은 토큰은 그대로 두고 나머지는 그 자리에서 사라지게 한다
fn reset(frames: &[Frame], shown: Option<&Frame>) -> Frame {
    let [first, _, ..] = frames else { return Frame::default() };
    let mut frame = first.clone();
    frame.at.retain(|id, place| shown.is_some_and(|f| f.at.get(id) == Some(place)));
    frame
}

#[cfg(test)]
mod tests {
    use super::reset;
    use crate::model::Frame;

    fn at(places: &[(&str, &str)]) -> Frame {
        let at = places.iter().map(|(t, n)| (t.to_string(), (n.to_string(), 0.0))).collect();
        Frame { at, ..Default::default() }
    }

    #[test]
    fn reset_keeps_what_stays_and_hides_what_moved() {
        let frames = [at(&[("a", "disk"), ("b", "controller")]), at(&[("a", "disk"), ("b", "disk")])];
        assert!(reset(&frames, Some(&frames[1])) == at(&[("a", "disk")]));
        assert!(reset(&frames, None) == at(&[]));
    }
}
