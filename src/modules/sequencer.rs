use yew::prelude::*;

use crate::ui::knob::Knob;
use crate::ui::led::Led;
use crate::ui::panel::Panel;
use crate::ui::route_label::RouteLabel;

const STEP_COUNT: usize = 8;

#[derive(Properties, PartialEq)]
pub struct SequencerModuleProps {
    pub title: AttrValue,
    pub clock_input_connected: bool,
    pub steps: Vec<f32>,
    pub current_step: Option<usize>,
    pub clock_input_green: bool,
    pub clock_input_red: bool,
    pub cv_green: bool,
    pub cv_red: bool,
    pub gate_green: bool,
    pub gate_red: bool,
    pub on_clock_input_select: Callback<()>,
    pub on_clock_input_hover_start: Callback<()>,
    pub on_clock_input_hover_end: Callback<()>,
    pub on_step_change: Callback<(usize, f32)>,
    pub on_cv_out_select: Callback<()>,
    pub on_cv_out_hover_start: Callback<()>,
    pub on_cv_out_hover_end: Callback<()>,
    pub on_gate_out_select: Callback<()>,
    pub on_gate_out_hover_start: Callback<()>,
    pub on_gate_out_hover_end: Callback<()>,
}

#[component]
pub fn SequencerModule(props: &SequencerModuleProps) -> Html {
    let step_cells = (0..STEP_COUNT).map(|index| {
        let step_value = props.steps[index];
        let on_step_change = props.on_step_change.clone();
        let onchange = Callback::from(move |new_value: f32| {
            on_step_change.emit((index, new_value));
        });

        html! {
            <div class="sequencer-step">
                <Led active={props.clock_input_connected && props.current_step == Some(index)} />
                <Knob
                    value={step_value}
                    label={(index + 1).to_string()}
                    onchange={onchange}
                />
            </div>
        }
    });

    html! {
        <Panel
            title={props.title.clone()}
            active={props.clock_input_connected}
            class="module-sequencer"
            width_units={9}
        >
            <div class="module-io module-io-split">
                <div class="module-io-section">
                    <span class="module-io-title">{ "IN" }</span>
                    <div class="module-io-column">
                        <RouteLabel
                            label="CLOCK INPUT"
                            green={props.clock_input_green}
                            red={props.clock_input_red}
                            onclick={props.on_clock_input_select.clone()}
                            onhoverstart={props.on_clock_input_hover_start.clone()}
                            onhoverend={props.on_clock_input_hover_end.clone()}
                        />
                    </div>
                </div>
                <div class="module-io-section">
                    <span class="module-io-title">{ "OUT" }</span>
                    <div class="module-io-row">
                        <RouteLabel
                            label="CV OUT"
                            green={props.cv_green}
                            red={props.cv_red}
                            onclick={props.on_cv_out_select.clone()}
                            onhoverstart={props.on_cv_out_hover_start.clone()}
                            onhoverend={props.on_cv_out_hover_end.clone()}
                        />
                        <RouteLabel
                            label="GATE OUT"
                            green={props.gate_green}
                            red={props.gate_red}
                            onclick={props.on_gate_out_select.clone()}
                            onhoverstart={props.on_gate_out_hover_start.clone()}
                            onhoverend={props.on_gate_out_hover_end.clone()}
                        />
                    </div>
                </div>
            </div>
            <div class="sequencer-grid">
                { for step_cells }
            </div>
        </Panel>
    }
}
