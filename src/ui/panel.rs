use yew::prelude::*;

use crate::ui::led::Led;

#[derive(Properties, PartialEq)]
pub struct PanelProps {
    /// Name displayed in the module header.
    pub title: AttrValue,
    /// Drives the header LED — true while the module is producing sound.
    pub active: bool,
    #[prop_or(2)]
    pub width_units: usize,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub header_actions: Html,
    pub children: Children,
}

/// Standard module panel: dark background, header with title + LED, children stacked below.
/// Every built module must be wrapped in a Panel.
#[component]
pub fn Panel(props: &PanelProps) -> Html {
    let style = format!("--module-width-units: {};", props.width_units);

    html! {
        <div class={classes!("module", props.class.clone())} style={style}>
            <div class="module-header">
                <span class="module-name">{ props.title.clone() }</span>
                <div class="module-header-right">
                    <Led active={props.active} />
                    { props.header_actions.clone() }
                </div>
            </div>
            { for props.children.iter() }
        </div>
    }
}
