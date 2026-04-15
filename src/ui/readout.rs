use yew::prelude::*;

use crate::ui::param_wrap::ParamWrap;

#[derive(Properties, PartialEq)]
pub struct ReadoutProps {
    pub value: AttrValue,
    #[prop_or_default]
    pub label: AttrValue,
}

#[component]
pub fn Readout(props: &ReadoutProps) -> Html {
    html! {
        <ParamWrap label={props.label.clone()}>
            <div class="readout">{ props.value.clone() }</div>
        </ParamWrap>
    }
}
