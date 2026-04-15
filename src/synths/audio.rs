use std::cell::RefCell;

use web_sys::AudioContext;

thread_local! {
    static AUDIO_CONTEXTS: RefCell<Vec<AudioContext>> = const { RefCell::new(Vec::new()) };
}

pub fn register_audio_context(ctx: &AudioContext) {
    AUDIO_CONTEXTS.with(|contexts| contexts.borrow_mut().push(ctx.clone()));
}

pub fn unlock_all_audio_contexts() {
    AUDIO_CONTEXTS.with(|contexts| {
        for ctx in contexts.borrow().iter() {
            let _ = ctx.resume();
        }
    });
}
