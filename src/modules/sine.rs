use std::cell::RefCell;
use std::rc::Rc;

use yew::prelude::*;

use crate::synths::sources::oscillator as synth;
use crate::synths::sources::oscillator::OscillatorHandles;
use crate::synths::sources::oscillator::Waveform;
use crate::storage::{load_f32, save_f32};
use crate::ui::knob::Knob;
use crate::ui::panel::Panel;
use crate::ui::route_label::RouteLabel;
use crate::ui::trigger_pad::TriggerPad;

const SINE_LEVEL_STORAGE_KEY: &str = "perilla.knob.sine.level";
const SINE_PITCH_STORAGE_KEY: &str = "perilla.knob.sine.pitch";

fn stop_sine(handles: &Rc<RefCell<Option<OscillatorHandles>>>) {
    if let Some(h) = handles.borrow_mut().take() {
        let _ = h.source.stop();
        let _ = h.ctx.close();
    }
}

fn start_sine(
    handles: &Rc<RefCell<Option<OscillatorHandles>>>,
    frequency: f32,
    level: f32,
) -> bool {
    if let Ok(h) = synth::start(Waveform::Sine, frequency, level) {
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

fn base_frequency(pitch: f32) -> f32 {
    55.0 * 2.0_f32.powf(pitch.clamp(0.0, 1.0) * 4.0)
}

fn effective_frequency(pitch: f32, pitch_connected: bool, pitch_amount: f32) -> f32 {
    let ratio = if pitch_connected {
        0.5 + pitch_amount.clamp(0.0, 1.0) * 1.5
    } else {
        1.0
    };
    base_frequency(pitch) * ratio
}

#[derive(Properties, PartialEq)]
pub struct SineModuleProps {
    pub master_muted: bool,
    pub velocity_connected: bool,
    pub velocity_amount: f32,
    pub external_gate_connected: bool,
    pub external_gate_active: bool,
    pub pitch_connected: bool,
    pub pitch_amount: f32,
    pub velocity_green: bool,
    pub velocity_red: bool,
    pub gate_input_green: bool,
    pub gate_input_red: bool,
    pub pitch_green: bool,
    pub pitch_red: bool,
    pub on_velocity_select: Callback<()>,
    pub on_velocity_hover_start: Callback<()>,
    pub on_velocity_hover_end: Callback<()>,
    pub on_gate_input_select: Callback<()>,
    pub on_gate_input_hover_start: Callback<()>,
    pub on_gate_input_hover_end: Callback<()>,
    pub on_pitch_select: Callback<()>,
    pub on_pitch_hover_start: Callback<()>,
    pub on_pitch_hover_end: Callback<()>,
}

#[component]
pub fn SineModule(props: &SineModuleProps) -> Html {
    let manual_gate_open = use_state(|| false);
    let level = use_state(|| {
        load_f32(SINE_LEVEL_STORAGE_KEY)
            .filter(|value| (0.0..=1.0).contains(value))
            .unwrap_or(0.6)
    });
    let pitch = use_state(|| {
        load_f32(SINE_PITCH_STORAGE_KEY)
            .filter(|value| (0.0..=1.0).contains(value))
            .unwrap_or(0.45)
    });

    let handles: Rc<RefCell<Option<OscillatorHandles>>> = use_mut_ref(|| None);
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
    let output_frequency =
        effective_frequency(*pitch, props.pitch_connected, props.pitch_amount).max(20.0);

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

    let on_level_change = {
        let level = level.clone();
        Callback::from(move |new_level: f32| level.set(new_level))
    };

    let on_pitch_change = {
        let pitch = pitch.clone();
        Callback::from(move |new_pitch: f32| pitch.set(new_pitch))
    };

    {
        use_effect_with(*level, move |level| {
            save_f32(SINE_LEVEL_STORAGE_KEY, *level);
        });
    }

    {
        use_effect_with(*pitch, move |pitch| {
            save_f32(SINE_PITCH_STORAGE_KEY, *pitch);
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
        use_effect_with(output_frequency, move |output_frequency| {
            if let Some(h) = handles.borrow().as_ref() {
                h.source.frequency().set_value(*output_frequency);
            }
        });
    }

    {
        let handles = handles.clone();
        use_effect_with((), move |_| {
            let _ = start_sine(&handles, output_frequency, gated_output_level);

            let handles = handles.clone();
            move || stop_sine(&handles)
        });
    }

    html! {
        <Panel
            title="SINE"
            active={gate_open && !props.master_muted}
            width_units={3}
        >
            <div class="module-control-row">
                <Knob
                    value={*pitch}
                    label="PITCH"
                    onchange={on_pitch_change}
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
                        <RouteLabel
                            label="PITCH"
                            green={props.pitch_green}
                            red={props.pitch_red}
                            onclick={props.on_pitch_select.clone()}
                            onhoverstart={props.on_pitch_hover_start.clone()}
                            onhoverend={props.on_pitch_hover_end.clone()}
                        />
                    </div>
                </div>
            </div>
        </Panel>
    }
}
