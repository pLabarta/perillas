use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct LedProps {
    pub active: bool,
}

#[component]
pub fn Led(props: &LedProps) -> Html {
    html! {
        <div class={if props.active { "led active" } else { "led" }} />
    }
}
