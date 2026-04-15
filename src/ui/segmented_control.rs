use yew::prelude::*;

use crate::ui::param_wrap::ParamWrap;

#[derive(Properties, PartialEq)]
pub struct SegmentedControlProps {
    pub selected: usize,
    pub options: Vec<AttrValue>,
    pub onchange: Callback<usize>,
    #[prop_or_default]
    pub label: AttrValue,
}

#[component]
pub fn SegmentedControl(props: &SegmentedControlProps) -> Html {
    html! {
        <ParamWrap label={props.label.clone()}>
            <div class="segmented-control">
                { for props.options.iter().enumerate().map(|(index, option)| {
                    let onchange = props.onchange.clone();
                    let onclick = Callback::from(move |_| onchange.emit(index));

                    html! {
                        <button
                            class={classes!(
                                "segmented-control-option",
                                (index == props.selected).then_some("active")
                            )}
                            onclick={onclick}
                        >
                            { option.clone() }
                        </button>
                    }
                }) }
            </div>
        </ParamWrap>
    }
}
