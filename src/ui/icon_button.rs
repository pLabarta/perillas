use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct IconButtonProps {
    pub icon: AttrValue,
    pub title: AttrValue,
    pub onclick: Callback<()>,
}

#[component]
pub fn IconButton(props: &IconButtonProps) -> Html {
    let onclick = {
        let onclick = props.onclick.clone();
        Callback::from(move |_| onclick.emit(()))
    };

    html! {
        <button class="icon-button" title={props.title.clone()} onclick={onclick}>
            { props.icon.clone() }
        </button>
    }
}
