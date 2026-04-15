use yew::prelude::*;

use crate::ui::param_wrap::ParamWrap;

#[derive(Properties, PartialEq)]
pub struct ToggleProps {
    /// Current position: false = left, true = right.
    pub value: bool,
    pub label_left: AttrValue,
    pub label_right: AttrValue,
    pub onchange: Callback<bool>,
    #[prop_or_default]
    pub label: AttrValue,
}

#[component]
pub fn Toggle(props: &ToggleProps) -> Html {
    let onchange = props.onchange.clone();
    let value = props.value;

    let onclick = Callback::from(move |_| onchange.emit(!value));

    html! {
        <ParamWrap label={props.label.clone()}>
            <div class="toggle-row">
                <span class={if !props.value { "toggle-label active" } else { "toggle-label" }}>
                    { props.label_left.clone() }
                </span>
                <button class="toggle-switch" onclick={onclick}>
                    <div class={if props.value { "toggle-thumb right" } else { "toggle-thumb left" }} />
                </button>
                <span class={if props.value { "toggle-label active" } else { "toggle-label" }}>
                    { props.label_right.clone() }
                </span>
            </div>
        </ParamWrap>
    }
}
