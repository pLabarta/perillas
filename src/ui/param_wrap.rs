use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ParamWrapProps {
    /// Optional label rendered below the control.
    #[prop_or_default]
    pub label: AttrValue,
    pub children: Children,
}

/// Stacks a control and its optional param label in a flex column.
/// Used by Knob, Toggle, and TriggerPad to avoid repeating the same
/// wrapper + label pattern in every component.
#[component]
pub fn ParamWrap(props: &ParamWrapProps) -> Html {
    html! {
        <div class="param-wrap">
            { for props.children.iter() }
            if !props.label.is_empty() {
                <span class="param-label">{ props.label.clone() }</span>
            }
        </div>
    }
}
