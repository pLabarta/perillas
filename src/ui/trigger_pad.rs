use yew::prelude::*;

use crate::ui::param_wrap::ParamWrap;
use crate::ui::pointer;

#[derive(Properties, PartialEq)]
pub struct TriggerPadProps {
    #[prop_or_default]
    pub label: AttrValue,
    /// Reflects the gate state — true while the gate is open. Used for visual feedback.
    pub active: bool,
    /// Fired when the pad is pressed (gate opens).
    pub onopen: Callback<()>,
    /// Fired when the pad is released or the pointer is cancelled (gate closes).
    pub onclose: Callback<()>,
}

/// Round momentary trigger pad. Hold to open the gate, release to close.
/// Uses pointer capture so the release event fires reliably even if the pointer
/// leaves the element.
#[component]
pub fn TriggerPad(props: &TriggerPadProps) -> Html {
    let onopen = props.onopen.clone();
    let onclose_up = props.onclose.clone();
    let onclose_cancel = props.onclose.clone();

    let onpointerdown = Callback::from(move |e: PointerEvent| {
        pointer::capture(&e);
        onopen.emit(());
    });

    let onpointerup = Callback::from(move |_: PointerEvent| {
        onclose_up.emit(());
    });

    let onpointercancel = Callback::from(move |_: PointerEvent| {
        onclose_cancel.emit(());
    });

    html! {
        <ParamWrap label={props.label.clone()}>
            <button
                class={if props.active { "trigger-pad-btn active" } else { "trigger-pad-btn" }}
                onpointerdown={onpointerdown}
                onpointerup={onpointerup}
                onpointercancel={onpointercancel}
            />
        </ParamWrap>
    }
}
