//! 단계 안의 장면을 시간에 맞춰 넘기는 재생기

use crate::model::{Frame, Lesson};
use leptos::prelude::*;
use std::time::Duration;

const FRAME_TIME: Duration = Duration::from_millis(1300);

#[derive(Clone, Copy)]
pub struct Player {
    pub frame: Memo<Frame>,
    pub paused: ReadSignal<bool>,
    set_paused: WriteSignal<bool>,
    set_tick: WriteSignal<usize>,
}

impl Player {
    /// tick 0은 이전 단계의 마지막 장면, 1부터가 이번 단계의 장면이다.
    /// 다시 보기를 누르면 0부터, 단계를 넘기면 1부터 재생한다.
    pub fn new(lesson: StoredValue<Lesson>, step: Memo<usize>) -> Self {
        let (tick, set_tick) = signal(1usize);
        let (paused, set_paused) = signal(false);
        Effect::new(move |_| { step.track(); set_tick.set(1); });
        Effect::new(move |_| {
            let count = lesson.with_value(|l| l.steps[step.get()].frames.len());
            if !paused.get() && tick.get() < count {
                let timer = set_timeout_with_handle(move || set_tick.update(|t| *t += 1), FRAME_TIME);
                on_cleanup(move || { if let Ok(t) = timer { t.clear() } });
            }
        });
        let frame = Memo::new(move |_| lesson.with_value(|l| frame_at(l, step.get(), tick.get())));
        Self { frame, paused, set_paused, set_tick }
    }

    pub fn replay(&self) {
        self.set_paused.set(false);
        self.set_tick.set(0);
    }

    pub fn toggle(&self) {
        self.set_paused.update(|p| *p = !*p);
    }
}

fn frame_at(lesson: &Lesson, step: usize, tick: usize) -> Frame {
    let frames = &lesson.steps[step].frames;
    let frame = match (step, tick) {
        (0, 0) => None,
        (_, 0) => lesson.steps[step - 1].frames.last(),
        _ => frames.get(tick - 1).or(frames.last()),
    };
    frame.cloned().unwrap_or_default()
}
