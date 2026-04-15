use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct RouteLabelProps {
    pub label: AttrValue,
    pub onclick: Callback<()>,
    #[prop_or_default]
    pub onhoverstart: Callback<()>,
    #[prop_or_default]
    pub onhoverend: Callback<()>,
    #[prop_or(false)]
    pub green: bool,
    #[prop_or(false)]
    pub red: bool,
}

#[component]
pub fn RouteLabel(props: &RouteLabelProps) -> Html {
    let onclick = {
        let onclick = props.onclick.clone();
        Callback::from(move |_| onclick.emit(()))
    };
    let onmouseenter = {
        let onhoverstart = props.onhoverstart.clone();
        Callback::from(move |_| onhoverstart.emit(()))
    };
    let onmouseleave = {
        let onhoverend = props.onhoverend.clone();
        Callback::from(move |_| onhoverend.emit(()))
    };

    html! {
        <button
            class={classes!(
                "route-label",
                props.green.then_some("green"),
                props.red.then_some("red"),
            )}
            onclick={onclick}
            onmouseenter={onmouseenter}
            onmouseleave={onmouseleave}
        >
            { props.label.clone() }
        </button>
    }
}
