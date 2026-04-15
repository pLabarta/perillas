use yew::prelude::*;

use crate::ui::icon_button::IconButton;

#[derive(Properties, PartialEq)]
pub struct ModalProps {
    pub title: AttrValue,
    pub onclose: Callback<()>,
    pub children: Children,
}

#[component]
pub fn Modal(props: &ModalProps) -> Html {
    let onclose = props.onclose.clone();
    let on_backdrop_click = Callback::from(move |_| onclose.emit(()));
    let on_dialog_click = Callback::from(|event: MouseEvent| event.stop_propagation());

    html! {
        <div class="modal-backdrop" onclick={on_backdrop_click}>
            <div class="modal" onclick={on_dialog_click}>
                <div class="modal-header">
                    <span class="modal-title">{ props.title.clone() }</span>
                    <IconButton icon="X" title="Close modal" onclick={props.onclose.clone()} />
                </div>
                { for props.children.iter() }
            </div>
        </div>
    }
}
