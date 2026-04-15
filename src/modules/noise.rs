use std::cell::RefCell;
use std::rc::Rc;

use yew::prelude::*;

use crate::synths::noise as synth;
use crate::synths::noise::NoiseHandles;
use crate::storage::{load_f32, save_f32};
use crate::ui::knob::Knob;
use crate::ui::panel::Panel;
use crate::ui::route_label::RouteLabel;
use crate::ui::toggle::Toggle;
use crate::ui::trigger_pad::TriggerPad;

const NOISE_LEVEL_STORAGE_KEY: &str = "perilla.knob.noise.level";

fn stop_noise(handles: &Rc<RefCell<Option<NoiseHandles>>>) {
    if let Some(h) = handles.borrow_mut().take() {
        let _ = h.ctx.close();
    }
}

fn start_noise(handles: &Rc<RefCell<Option<NoiseHandles>>>, pink_mode: bool, level: f32) -> bool {
    if let Ok(h) = synth::start(pink_mode, level) {
        let _ = h.ctx.resume();
        *handles.borrow_mut() = Some(h);
        true
    } else {
        false
    }
}

fn effective_level(level: f32, velocity_connected: bool, velocity_amount: f32) -> f32 {
    if velocity_connected {
        (level * velocity_amount).clamp(0.0, 1.0)
    } else {
        level
    }
}

#[derive(Properties, PartialEq)]
pub struct NoiseModuleProps {
    pub master_muted: bool,
    pub velocity_connected: bool,
    pub velocity_amount: f32,
    pub external_gate_connected: bool,
    pub external_gate_active: bool,
    pub velocity_green: bool,
    pub velocity_red: bool,
    pub gate_input_green: bool,
    pub gate_input_red: bool,
    pub on_velocity_select: Callback<()>,
    pub on_velocity_hover_start: Callback<()>,
    pub on_velocity_hover_end: Callback<()>,
    pub on_gate_input_select: Callback<()>,
    pub on_gate_input_hover_start: Callback<()>,
    pub on_gate_input_hover_end: Callback<()>,
}

#[component]
pub fn NoiseModule(props: &NoiseModuleProps) -> Html {
    let manual_gate_open = use_state(|| false);
    let pink_mode = use_state(|| false);
    let level = use_state(|| {
        load_f32(NOISE_LEVEL_STORAGE_KEY)
            .filter(|value| (0.0..=1.0).contains(value))
            .unwrap_or(0.7)
    });

    let handles: Rc<RefCell<Option<NoiseHandles>>> = use_mut_ref(|| None);
    let gate_open = if props.external_gate_connected {
        props.external_gate_active
    } else {
        *manual_gate_open
    };
    let output_level = effective_level(*level, props.velocity_connected, props.velocity_amount);
    let gated_output_level = if props.master_muted || !gate_open {
        0.0
    } else {
        output_level
    };

    let on_gate_open = {
        let manual_gate_open = manual_gate_open.clone();
        let external_gate_connected = props.external_gate_connected;
        Callback::from(move |()| {
            if !external_gate_connected {
                manual_gate_open.set(true);
            }
        })
    };

    let on_gate_close = {
        let manual_gate_open = manual_gate_open.clone();
        let external_gate_connected = props.external_gate_connected;
        Callback::from(move |()| {
            if !external_gate_connected {
                manual_gate_open.set(false);
            }
        })
    };

    let on_type_change = {
        let pink_mode = pink_mode.clone();
        Callback::from(move |new_pink: bool| {
            pink_mode.set(new_pink);
        })
    };

    let on_level_change = {
        let level = level.clone();
        Callback::from(move |new_level: f32| {
            level.set(new_level);
        })
    };

    {
        use_effect_with(*level, move |level| {
            save_f32(NOISE_LEVEL_STORAGE_KEY, *level);
        });
    }

    {
        let handles = handles.clone();
        use_effect_with(gated_output_level, move |gated_output_level| {
            if let Some(h) = handles.borrow().as_ref() {
                h.gain.gain().set_value(*gated_output_level);
            }
        });
    }

    {
        let handles = handles.clone();
        let gated_output_level = gated_output_level;
        use_effect_with(*pink_mode, move |pink_mode| {
            stop_noise(&handles);
            let _ = start_noise(&handles, *pink_mode, gated_output_level);
        });
    }

    {
        let handles = handles.clone();
        use_effect_with((), move |_| {
            let handles = handles.clone();
            move || stop_noise(&handles)
        });
    }

    html! {
        <Panel
            title="NOISE"
            active={gate_open && !props.master_muted}
            class="module-noise"
            width_units={5}
        >
            <div class="module-noise-layout">
                <div class="module-io module-io-single">
                    <div class="module-io-section">
                        <span class="module-io-title">{ "IN" }</span>
                        <div class="module-io-column">
                            <RouteLabel
                                label="VELOCITY"
                                green={props.velocity_green}
                                red={props.velocity_red}
                                onclick={props.on_velocity_select.clone()}
                                onhoverstart={props.on_velocity_hover_start.clone()}
                                onhoverend={props.on_velocity_hover_end.clone()}
                            />
                            <RouteLabel
                                label="GATE INPUT"
                                green={props.gate_input_green}
                                red={props.gate_input_red}
                                onclick={props.on_gate_input_select.clone()}
                                onhoverstart={props.on_gate_input_hover_start.clone()}
                                onhoverend={props.on_gate_input_hover_end.clone()}
                            />
                        </div>
                    </div>
                </div>
                <div class="module-noise-controls">
                    <Toggle
                        value={*pink_mode}
                        label_left="W"
                        label_right="P"
                        label="TYPE"
                        onchange={on_type_change}
                    />
                    <Knob
                        value={*level}
                        label="LEVEL"
                        onchange={on_level_change}
                    />
                    <TriggerPad
                        label="GATE"
                        active={gate_open}
                        onopen={on_gate_open}
                        onclose={on_gate_close}
                    />
                </div>
            </div>
        </Panel>
    }
}
