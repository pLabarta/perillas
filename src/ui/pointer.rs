use web_sys::wasm_bindgen::JsCast;

/// Captures the pointer on the event's target element and suppresses the
/// default browser action. Call this at the start of every `onpointerdown`
/// handler so that `onpointerup` and `onpointercancel` fire reliably even
/// when the pointer moves outside the element.
pub fn capture(e: &web_sys::PointerEvent) {
    e.prevent_default();
    if let Some(el) = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
        let _ = el.set_pointer_capture(e.pointer_id());
    }
}
