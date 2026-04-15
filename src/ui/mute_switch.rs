use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct MuteSwitchProps {
    pub muted: bool,
    pub onclick: Callback<()>,
}

#[component]
pub fn MuteSwitch(props: &MuteSwitchProps) -> Html {
    let onclick = {
        let onclick = props.onclick.clone();
        Callback::from(move |_| onclick.emit(()))
    };

    html! {
        <button
            class={classes!("master-mute", (!props.muted).then_some("live"))}
            onclick={onclick}
        >
            <span class="master-mute-label">{ "MASTER" }</span>
            <span class="master-mute-state">
                { if props.muted { "MUTED" } else { "LIVE" } }
            </span>
        </button>
    }
}
