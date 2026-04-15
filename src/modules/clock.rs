use yew::prelude::*;

use crate::ui::knob::Knob;
use crate::ui::panel::Panel;
use crate::ui::readout::Readout;
use crate::ui::route_label::RouteLabel;

const MIN_BPM: f32 = 40.0;
const MAX_BPM: f32 = 300.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ClockOutput {
    Full,
    Half,
    Quarter,
}

impl ClockOutput {
    pub fn pulse_multiplier(self) -> f64 {
        match self {
            Self::Full => 1.0,
            Self::Half => 2.0,
            Self::Quarter => 4.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Full => "FULL",
            Self::Half => "HALF",
            Self::Quarter => "QUART",
        }
    }

    pub fn storage_value(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Half => "half",
            Self::Quarter => "quarter",
        }
    }

    pub fn from_storage_value(value: &str) -> Option<Self> {
        match value {
            "full" => Some(Self::Full),
            "half" => Some(Self::Half),
            "quarter" => Some(Self::Quarter),
            _ => None,
        }
    }
}

fn bpm_to_normalized(bpm: f32) -> f32 {
    ((bpm - MIN_BPM) / (MAX_BPM - MIN_BPM)).clamp(0.0, 1.0)
}

fn normalized_to_bpm(value: f32) -> f32 {
    MIN_BPM + value.clamp(0.0, 1.0) * (MAX_BPM - MIN_BPM)
}

#[derive(Properties, PartialEq)]
pub struct ClockModuleProps {
    pub bpm: f32,
    pub on_bpm_change: Callback<f32>,
    pub full_green: bool,
    pub full_red: bool,
    pub on_full_select: Callback<()>,
    pub on_full_hover_start: Callback<()>,
    pub on_full_hover_end: Callback<()>,
    pub half_green: bool,
    pub half_red: bool,
    pub on_half_select: Callback<()>,
    pub on_half_hover_start: Callback<()>,
    pub on_half_hover_end: Callback<()>,
    pub quarter_green: bool,
    pub quarter_red: bool,
    pub on_quarter_select: Callback<()>,
    pub on_quarter_hover_start: Callback<()>,
    pub on_quarter_hover_end: Callback<()>,
}

#[component]
pub fn ClockModule(props: &ClockModuleProps) -> Html {
    let on_bpm_change = {
        let on_bpm_change = props.on_bpm_change.clone();
        Callback::from(move |value: f32| on_bpm_change.emit(normalized_to_bpm(value).round()))
    };

    let bpm_display = format!("{:.0}", props.bpm.round());

    html! {
        <Panel title="CLOCK" active={false} width_units={4}>
            <Knob
                value={bpm_to_normalized(props.bpm)}
                label="BPM"
                onchange={on_bpm_change}
            />
            <Readout value={bpm_display} label="TEMPO" />
            <div class="module-io module-io-single">
                <div class="module-io-section">
                    <span class="module-io-title">{ "OUT" }</span>
                    <div class="module-io-row">
                        <RouteLabel
                            label={ClockOutput::Full.label()}
                            green={props.full_green}
                            red={props.full_red}
                            onclick={props.on_full_select.clone()}
                            onhoverstart={props.on_full_hover_start.clone()}
                            onhoverend={props.on_full_hover_end.clone()}
                        />
                        <RouteLabel
                            label={ClockOutput::Half.label()}
                            green={props.half_green}
                            red={props.half_red}
                            onclick={props.on_half_select.clone()}
                            onhoverstart={props.on_half_hover_start.clone()}
                            onhoverend={props.on_half_hover_end.clone()}
                        />
                        <RouteLabel
                            label={ClockOutput::Quarter.label()}
                            green={props.quarter_green}
                            red={props.quarter_red}
                            onclick={props.on_quarter_select.clone()}
                            onhoverstart={props.on_quarter_hover_start.clone()}
                            onhoverend={props.on_quarter_hover_end.clone()}
                        />
                    </div>
                </div>
            </div>
        </Panel>
    }
}
