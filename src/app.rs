use gloo_timers::callback::{Interval, Timeout};
use js_sys::Date;
use tracing::warn;
use yew::prelude::*;

use crate::modules::clock::ClockModule;
use crate::modules::clock::ClockOutput;
use crate::modules::noise::NoiseModule;
use crate::modules::sequencer::SequencerModule;
use crate::modules::sine::SineModule;
use crate::synths::audio::unlock_all_audio_contexts;
use crate::storage::{load_f32, load_string, save_f32, save_string};
use crate::ui::mute_switch::MuteSwitch;

const SEQUENCER_COUNT: usize = 3;
const STEP_COUNT: usize = 8;
const DEFAULT_STEPS: [f32; STEP_COUNT] = [0.15, 0.35, 0.55, 0.75, 0.25, 0.65, 0.45, 0.85];
const PATCH_ROUTES_STORAGE_KEY: &str = "perilla.patch-routes";
const BPM_STORAGE_KEY: &str = "perilla.knob.bpm";
const SEQUENCER_STEPS_STORAGE_KEY: &str = "perilla.knob.sequencer-steps";

#[derive(Clone, PartialEq, Eq)]
struct PatchRoutes {
    sequencer_clock_source: Vec<Option<ClockOutput>>,
    noise_velocity_source: Option<usize>,
    noise_gate_source: Option<usize>,
    sine_velocity_source: Option<usize>,
    sine_gate_source: Option<usize>,
    sine_pitch_source: Option<usize>,
}

impl Default for PatchRoutes {
    fn default() -> Self {
        Self {
            sequencer_clock_source: vec![Some(ClockOutput::Quarter); SEQUENCER_COUNT],
            noise_velocity_source: Some(0),
            noise_gate_source: Some(0),
            sine_velocity_source: Some(1),
            sine_gate_source: Some(1),
            sine_pitch_source: Some(2),
        }
    }
}

fn parse_clock_sources(value: &str) -> Option<Vec<Option<ClockOutput>>> {
    let entries = value.split(',').collect::<Vec<_>>();
    (entries.len() == SEQUENCER_COUNT).then_some(())?;

    entries
        .into_iter()
        .map(|entry| {
            if entry == "none" {
                Some(None)
            } else if entry == "0" {
                Some(None)
            } else if entry == "1" {
                Some(Some(ClockOutput::Quarter))
            } else {
                ClockOutput::from_storage_value(entry).map(Some)
            }
        })
        .collect()
}

fn parse_source_index(value: &str) -> Option<Option<usize>> {
    if value == "none" {
        return Some(None);
    }

    value
        .parse::<usize>()
        .ok()
        .filter(|index| *index < SEQUENCER_COUNT)
        .map(Some)
}

fn serialize_patch_routes(routes: &PatchRoutes) -> String {
    let clock_sources = routes
        .sequencer_clock_source
        .iter()
        .map(|source| {
            source
                .map(|source| source.storage_value().to_string())
                .unwrap_or_else(|| "none".into())
        })
        .collect::<Vec<_>>()
        .join(",");
    let serialize_source =
        |source: Option<usize>| source.map(|index| index.to_string()).unwrap_or_else(|| "none".into());

    format!(
        "clock={connected};noise_velocity={noise_velocity};noise_gate={noise_gate};sine_velocity={sine_velocity};sine_gate={sine_gate};sine_pitch={sine_pitch}",
        connected = clock_sources,
        noise_velocity = serialize_source(routes.noise_velocity_source),
        noise_gate = serialize_source(routes.noise_gate_source),
        sine_velocity = serialize_source(routes.sine_velocity_source),
        sine_gate = serialize_source(routes.sine_gate_source),
        sine_pitch = serialize_source(routes.sine_pitch_source),
    )
}

fn deserialize_patch_routes(raw: &str) -> Option<PatchRoutes> {
    let mut routes = PatchRoutes::default();

    for field in raw.split(';') {
        let Some((key, value)) = field.split_once('=') else {
            continue;
        };

        match key {
            "clock" => routes.sequencer_clock_source = parse_clock_sources(value)?,
            "noise_velocity" => routes.noise_velocity_source = parse_source_index(value)?,
            "noise_gate" => routes.noise_gate_source = parse_source_index(value)?,
            "sine_velocity" => routes.sine_velocity_source = parse_source_index(value)?,
            "sine_gate" => routes.sine_gate_source = parse_source_index(value)?,
            "sine_pitch" => routes.sine_pitch_source = parse_source_index(value)?,
            _ => {}
        }
    }

    Some(routes)
}

fn load_patch_routes() -> PatchRoutes {
    let Some(raw) = load_string(PATCH_ROUTES_STORAGE_KEY) else {
        return PatchRoutes::default();
    };

    match deserialize_patch_routes(&raw) {
        Some(routes) => routes,
        None => {
            warn!("Ignoring invalid patch route data from local storage");
            PatchRoutes::default()
        }
    }
}

fn save_patch_routes(routes: &PatchRoutes) {
    save_string(PATCH_ROUTES_STORAGE_KEY, &serialize_patch_routes(routes));
}

fn deserialize_sequencer_steps(raw: &str) -> Option<Vec<Vec<f32>>> {
    let sequencers = raw.split(';').collect::<Vec<_>>();
    (sequencers.len() == SEQUENCER_COUNT).then_some(())?;

    sequencers
        .into_iter()
        .map(|sequencer| {
            let steps = sequencer
                .split(',')
                .map(|step| step.parse::<f32>().ok().filter(|value| (0.0..=1.0).contains(value)))
                .collect::<Option<Vec<_>>>()?;

            (steps.len() == STEP_COUNT).then_some(steps)
        })
        .collect()
}

fn serialize_sequencer_steps(steps: &[Vec<f32>]) -> String {
    steps.iter()
        .map(|sequencer| {
            sequencer
                .iter()
                .map(|step| step.to_string())
                .collect::<Vec<_>>()
                .join(",")
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn load_bpm() -> f32 {
    load_f32(BPM_STORAGE_KEY)
        .filter(|value| (40.0..=300.0).contains(value))
        .unwrap_or(120.0)
}

fn load_sequencer_steps() -> Vec<Vec<f32>> {
    let Some(raw) = load_string(SEQUENCER_STEPS_STORAGE_KEY) else {
        return vec![DEFAULT_STEPS.to_vec(); SEQUENCER_COUNT];
    };

    match deserialize_sequencer_steps(&raw) {
        Some(steps) => steps,
        None => {
            warn!("Ignoring invalid sequencer knob data from local storage");
            vec![DEFAULT_STEPS.to_vec(); SEQUENCER_COUNT]
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum InputPort {
    SequencerClock(usize),
    NoiseVelocity,
    NoiseGate,
    SineVelocity,
    SineGate,
    SinePitch,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OutputPort {
    Clock(ClockOutput),
    SequencerCv(usize),
    SequencerGate(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PortRef {
    Input(InputPort),
    Output(OutputPort),
}

fn input_connection(
    input: InputPort,
    sequencer_clock_source: &[Option<ClockOutput>],
    noise_velocity_source: Option<usize>,
    noise_gate_source: Option<usize>,
    sine_velocity_source: Option<usize>,
    sine_gate_source: Option<usize>,
    sine_pitch_source: Option<usize>,
) -> Option<OutputPort> {
    match input {
        InputPort::SequencerClock(index) => sequencer_clock_source[index].map(OutputPort::Clock),
        InputPort::NoiseVelocity => noise_velocity_source.map(OutputPort::SequencerCv),
        InputPort::NoiseGate => noise_gate_source.map(OutputPort::SequencerGate),
        InputPort::SineVelocity => sine_velocity_source.map(OutputPort::SequencerCv),
        InputPort::SineGate => sine_gate_source.map(OutputPort::SequencerGate),
        InputPort::SinePitch => sine_pitch_source.map(OutputPort::SequencerCv),
    }
}

fn output_connections(
    output: OutputPort,
    sequencer_clock_source: &[Option<ClockOutput>],
    noise_velocity_source: Option<usize>,
    noise_gate_source: Option<usize>,
    sine_velocity_source: Option<usize>,
    sine_gate_source: Option<usize>,
    sine_pitch_source: Option<usize>,
) -> Vec<InputPort> {
    let mut ports = Vec::new();

    match output {
        OutputPort::Clock(output_kind) => {
            for (index, source) in sequencer_clock_source.iter().enumerate() {
                if *source == Some(output_kind) {
                    ports.push(InputPort::SequencerClock(index));
                }
            }
        }
        OutputPort::SequencerCv(index) => {
            if noise_velocity_source == Some(index) {
                ports.push(InputPort::NoiseVelocity);
            }
            if sine_velocity_source == Some(index) {
                ports.push(InputPort::SineVelocity);
            }
            if sine_pitch_source == Some(index) {
                ports.push(InputPort::SinePitch);
            }
        }
        OutputPort::SequencerGate(index) => {
            if noise_gate_source == Some(index) {
                ports.push(InputPort::NoiseGate);
            }
            if sine_gate_source == Some(index) {
                ports.push(InputPort::SineGate);
            }
        }
    }

    ports
}

fn port_green(
    port: PortRef,
    hovered_port: Option<PortRef>,
    sequencer_clock_source: &[Option<ClockOutput>],
    noise_velocity_source: Option<usize>,
    noise_gate_source: Option<usize>,
    sine_velocity_source: Option<usize>,
    sine_gate_source: Option<usize>,
    sine_pitch_source: Option<usize>,
) -> bool {
    match hovered_port {
        Some(PortRef::Input(input)) => {
            input_connection(
                input,
                sequencer_clock_source,
                noise_velocity_source,
                noise_gate_source,
                sine_velocity_source,
                sine_gate_source,
                sine_pitch_source,
            )
            .map(|output| port == PortRef::Input(input) || port == PortRef::Output(output))
            .unwrap_or(false)
        }
        Some(PortRef::Output(output)) => {
            let connected_inputs = output_connections(
                output,
                sequencer_clock_source,
                noise_velocity_source,
                noise_gate_source,
                sine_velocity_source,
                sine_gate_source,
                sine_pitch_source,
            );

            !connected_inputs.is_empty()
                && (port == PortRef::Output(output)
                    || connected_inputs
                        .iter()
                        .any(|input| port == PortRef::Input(*input)))
        }
        None => false,
    }
}

fn port_red(
    port: PortRef,
    hovered_port: Option<PortRef>,
    selected_input: Option<InputPort>,
    sequencer_clock_source: &[Option<ClockOutput>],
    noise_velocity_source: Option<usize>,
    noise_gate_source: Option<usize>,
    sine_velocity_source: Option<usize>,
    sine_gate_source: Option<usize>,
    sine_pitch_source: Option<usize>,
) -> bool {
    if port_green(
        port,
        hovered_port,
        sequencer_clock_source,
        noise_velocity_source,
        noise_gate_source,
        sine_velocity_source,
        sine_gate_source,
        sine_pitch_source,
    ) {
        return false;
    }

    if hovered_port == Some(port) {
        return true;
    }

    matches!(port, PortRef::Input(input) if Some(input) == selected_input)
}

fn routed_step_value(
    source: Option<usize>,
    steps: &[Vec<f32>],
    current_steps: &[Option<usize>],
) -> f32 {
    source
        .and_then(|sequencer| current_steps[sequencer].map(|step| steps[sequencer][step]))
        .unwrap_or(0.0)
}

fn routed_gate_active(source: Option<usize>, gate_high: &[bool]) -> bool {
    source.map(|sequencer| gate_high[sequencer]).unwrap_or(false)
}

#[component]
pub fn App() -> Html {
    let initial_routes = use_state(load_patch_routes);

    let bpm = use_state(load_bpm);
    let master_muted = use_state(|| true);
    let selected_input = use_state(|| None::<InputPort>);
    let hovered_port = use_state(|| None::<PortRef>);

    let sequencer_clock_source = {
        let initial_routes = initial_routes.clone();
        use_state(move || initial_routes.sequencer_clock_source.clone())
    };
    let sequencer_steps = use_state(load_sequencer_steps);
    let sequencer_current_steps = use_state(|| vec![None; SEQUENCER_COUNT]);
    let sequencer_gate_high = use_state(|| vec![false; SEQUENCER_COUNT]);

    let noise_velocity_source = {
        let initial_routes = initial_routes.clone();
        use_state(move || initial_routes.noise_velocity_source)
    };
    let noise_gate_source = {
        let initial_routes = initial_routes.clone();
        use_state(move || initial_routes.noise_gate_source)
    };
    let sine_velocity_source = {
        let initial_routes = initial_routes.clone();
        use_state(move || initial_routes.sine_velocity_source)
    };
    let sine_gate_source = {
        let initial_routes = initial_routes.clone();
        use_state(move || initial_routes.sine_gate_source)
    };
    let sine_pitch_source = {
        let initial_routes = initial_routes.clone();
        use_state(move || initial_routes.sine_pitch_source)
    };

    let clock_pulses = use_state(|| vec![0_u64; 3]);
    let clock_pulse_ref = use_mut_ref(|| vec![0_u64; 3]);
    let last_processed_pulses = use_mut_ref(|| vec![0_u64; 3]);
    let bpm_ref = use_mut_ref(|| 120.0_f32);
    let scheduler_last_ms = use_mut_ref(Date::now);
    let scheduler_accumulator_ms = use_mut_ref(|| vec![0.0_f64; 3]);
    let gate_timeouts = use_mut_ref(|| {
        (0..SEQUENCER_COUNT)
            .map(|_| None::<Timeout>)
            .collect::<Vec<_>>()
    });

    let on_bpm_change = {
        let bpm = bpm.clone();
        Callback::from(move |new_bpm: f32| bpm.set(new_bpm))
    };

    let on_master_mute_toggle = {
        let master_muted = master_muted.clone();
        Callback::from(move |()| {
            if *master_muted {
                unlock_all_audio_contexts();
            }
            master_muted.set(!*master_muted);
        })
    };

    {
        let bpm_ref = bpm_ref.clone();
        use_effect_with(*bpm, move |bpm| {
            *bpm_ref.borrow_mut() = *bpm;
        });
    }

    {
        use_effect_with(*bpm, move |bpm| {
            save_f32(BPM_STORAGE_KEY, *bpm);
        });
    }

    {
        let bpm_ref = bpm_ref.clone();
        let clock_pulses = clock_pulses.clone();
        let clock_pulse_ref = clock_pulse_ref.clone();
        let scheduler_last_ms = scheduler_last_ms.clone();
        let scheduler_accumulator_ms = scheduler_accumulator_ms.clone();
        use_effect_with((), move |_| {
            *scheduler_last_ms.borrow_mut() = Date::now();
            *scheduler_accumulator_ms.borrow_mut() = vec![0.0_f64; 3];

            let interval = Interval::new(16, move || {
                let now = Date::now();
                let elapsed = now - *scheduler_last_ms.borrow();
                *scheduler_last_ms.borrow_mut() = now;

                let bpm = (*bpm_ref.borrow()).max(1.0) as f64;
                let outputs = [ClockOutput::Full, ClockOutput::Half, ClockOutput::Quarter];
                let mut accumulators = scheduler_accumulator_ms.borrow_mut();
                let mut emitted = vec![0_u64; outputs.len()];

                for (index, output) in outputs.iter().enumerate() {
                    let period_ms = 60_000.0 / bpm / output.pulse_multiplier();
                    accumulators[index] += elapsed.max(0.0);

                    while accumulators[index] >= period_ms {
                        accumulators[index] -= period_ms;
                        emitted[index] += 1;
                    }
                }
                drop(accumulators);

                if emitted.iter().any(|count| *count > 0) {
                    let mut pulses = clock_pulse_ref.borrow_mut();
                    let mut next = (*pulses).clone();
                    for (index, count) in emitted.iter().enumerate() {
                        next[index] += *count;
                    }
                    *pulses = next.clone();
                    clock_pulses.set(next);
                }
            });

            move || drop(interval)
        });
    }

    {
        let sequencer_clock_source = sequencer_clock_source.clone();
        let sequencer_current_steps = sequencer_current_steps.clone();
        let sequencer_gate_high = sequencer_gate_high.clone();
        let last_processed_pulses = last_processed_pulses.clone();
        let gate_timeouts = gate_timeouts.clone();
        let deps = ((*sequencer_clock_source).clone(), (*clock_pulses).clone());
        use_effect_with(deps, move |(clock_sources, clock_pulses)| {
            let mut next_steps = (*sequencer_current_steps).clone();
            let mut next_gates = (*sequencer_gate_high).clone();
            let mut changed = false;

            for index in 0..SEQUENCER_COUNT {
                if clock_sources[index].is_none() {
                    if next_steps[index].is_some() || next_gates[index] {
                        next_steps[index] = None;
                        next_gates[index] = false;
                        changed = true;
                    }
                    gate_timeouts.borrow_mut()[index] = None;
                }
            }

            let mut processed = last_processed_pulses.borrow_mut();
            let deltas = clock_pulses
                .iter()
                .enumerate()
                .map(|(index, pulse)| {
                    let delta = pulse.saturating_sub(processed[index]) as usize;
                    processed[index] = *pulse;
                    delta
                })
                .collect::<Vec<_>>();
            drop(processed);

            for index in 0..SEQUENCER_COUNT {
                let Some(clock_output) = clock_sources[index] else {
                    continue;
                };
                let delta = deltas[match clock_output {
                    ClockOutput::Full => 0,
                    ClockOutput::Half => 1,
                    ClockOutput::Quarter => 2,
                }];
                if delta == 0 {
                    continue;
                }

                next_steps[index] = Some(match next_steps[index] {
                    Some(step) => (step + delta) % STEP_COUNT,
                    None => (delta - 1) % STEP_COUNT,
                });
                next_gates[index] = true;
                changed = true;

                let gate_high = sequencer_gate_high.clone();
                let timeout = Timeout::new(80, move || {
                    let mut next = (*gate_high).clone();
                    next[index] = false;
                    gate_high.set(next);
                });
                gate_timeouts.borrow_mut()[index] = Some(timeout);
            }

            if changed {
                sequencer_current_steps.set(next_steps);
                sequencer_gate_high.set(next_gates);
            }
        });
    }

    {
        let deps = (
            (*sequencer_clock_source).clone(),
            *noise_velocity_source,
            *noise_gate_source,
            *sine_velocity_source,
            *sine_gate_source,
            *sine_pitch_source,
        );
        use_effect_with(deps, move |deps| {
            let routes = PatchRoutes {
                sequencer_clock_source: deps.0.clone(),
                noise_velocity_source: deps.1,
                noise_gate_source: deps.2,
                sine_velocity_source: deps.3,
                sine_gate_source: deps.4,
                sine_pitch_source: deps.5,
            };

            save_patch_routes(&routes);
        });
    }

    {
        let steps = (*sequencer_steps).clone();
        use_effect_with(steps, move |steps| {
            save_string(SEQUENCER_STEPS_STORAGE_KEY, &serialize_sequencer_steps(steps));
        });
    }

    let make_clock_output_select = |output: ClockOutput| {
        let selected_input = selected_input.clone();
        let sequencer_clock_source = sequencer_clock_source.clone();
        Callback::from(move |()| {
            if let Some(InputPort::SequencerClock(index)) = *selected_input {
                let mut next = (*sequencer_clock_source).clone();
                next[index] = Some(output);
                sequencer_clock_source.set(next);
                selected_input.set(None);
            }
        })
    };

    let make_clock_output_hover_start = |output: ClockOutput| {
        let hovered_port = hovered_port.clone();
        Callback::from(move |()| hovered_port.set(Some(PortRef::Output(OutputPort::Clock(output)))))
    };
    let clock_output_hover_end = {
        let hovered_port = hovered_port.clone();
        Callback::from(move |()| hovered_port.set(None))
    };

    let clock_full_green = port_green(
        PortRef::Output(OutputPort::Clock(ClockOutput::Full)),
        *hovered_port,
        &*sequencer_clock_source,
        *noise_velocity_source,
        *noise_gate_source,
        *sine_velocity_source,
        *sine_gate_source,
        *sine_pitch_source,
    );
    let clock_full_red = port_red(
        PortRef::Output(OutputPort::Clock(ClockOutput::Full)),
        *hovered_port,
        *selected_input,
        &*sequencer_clock_source,
        *noise_velocity_source,
        *noise_gate_source,
        *sine_velocity_source,
        *sine_gate_source,
        *sine_pitch_source,
    );
    let clock_half_green = port_green(
        PortRef::Output(OutputPort::Clock(ClockOutput::Half)),
        *hovered_port,
        &*sequencer_clock_source,
        *noise_velocity_source,
        *noise_gate_source,
        *sine_velocity_source,
        *sine_gate_source,
        *sine_pitch_source,
    );
    let clock_half_red = port_red(
        PortRef::Output(OutputPort::Clock(ClockOutput::Half)),
        *hovered_port,
        *selected_input,
        &*sequencer_clock_source,
        *noise_velocity_source,
        *noise_gate_source,
        *sine_velocity_source,
        *sine_gate_source,
        *sine_pitch_source,
    );
    let clock_quarter_green = port_green(
        PortRef::Output(OutputPort::Clock(ClockOutput::Quarter)),
        *hovered_port,
        &*sequencer_clock_source,
        *noise_velocity_source,
        *noise_gate_source,
        *sine_velocity_source,
        *sine_gate_source,
        *sine_pitch_source,
    );
    let clock_quarter_red = port_red(
        PortRef::Output(OutputPort::Clock(ClockOutput::Quarter)),
        *hovered_port,
        *selected_input,
        &*sequencer_clock_source,
        *noise_velocity_source,
        *noise_gate_source,
        *sine_velocity_source,
        *sine_gate_source,
        *sine_pitch_source,
    );

    let sequencer_nodes = (0..SEQUENCER_COUNT).map(|index| {
        let clock_input_port = PortRef::Input(InputPort::SequencerClock(index));
        let cv_output_port = PortRef::Output(OutputPort::SequencerCv(index));
        let gate_output_port = PortRef::Output(OutputPort::SequencerGate(index));

        let clock_input_green = port_green(
            clock_input_port,
            *hovered_port,
            &*sequencer_clock_source,
            *noise_velocity_source,
            *noise_gate_source,
            *sine_velocity_source,
            *sine_gate_source,
            *sine_pitch_source,
        );
        let clock_input_red = port_red(
            clock_input_port,
            *hovered_port,
            *selected_input,
            &*sequencer_clock_source,
            *noise_velocity_source,
            *noise_gate_source,
            *sine_velocity_source,
            *sine_gate_source,
            *sine_pitch_source,
        );
        let cv_green = port_green(
            cv_output_port,
            *hovered_port,
            &*sequencer_clock_source,
            *noise_velocity_source,
            *noise_gate_source,
            *sine_velocity_source,
            *sine_gate_source,
            *sine_pitch_source,
        );
        let cv_red = port_red(
            cv_output_port,
            *hovered_port,
            *selected_input,
            &*sequencer_clock_source,
            *noise_velocity_source,
            *noise_gate_source,
            *sine_velocity_source,
            *sine_gate_source,
            *sine_pitch_source,
        );
        let gate_green = port_green(
            gate_output_port,
            *hovered_port,
            &*sequencer_clock_source,
            *noise_velocity_source,
            *noise_gate_source,
            *sine_velocity_source,
            *sine_gate_source,
            *sine_pitch_source,
        );
        let gate_red = port_red(
            gate_output_port,
            *hovered_port,
            *selected_input,
            &*sequencer_clock_source,
            *noise_velocity_source,
            *noise_gate_source,
            *sine_velocity_source,
            *sine_gate_source,
            *sine_pitch_source,
        );

        let on_clock_input_select = {
            let selected_input = selected_input.clone();
            Callback::from(move |()| {
                selected_input.set(if *selected_input == Some(InputPort::SequencerClock(index)) {
                    None
                } else {
                    Some(InputPort::SequencerClock(index))
                });
            })
        };

        let on_step_change = {
            let sequencer_steps = sequencer_steps.clone();
            Callback::from(move |(step_index, value): (usize, f32)| {
                let mut next = (*sequencer_steps).clone();
                next[index][step_index] = value;
                sequencer_steps.set(next);
            })
        };

        let on_cv_out_select = {
            let selected_input = selected_input.clone();
            let noise_velocity_source = noise_velocity_source.clone();
            let sine_velocity_source = sine_velocity_source.clone();
            let sine_pitch_source = sine_pitch_source.clone();
            Callback::from(move |()| match *selected_input {
                Some(InputPort::NoiseVelocity) => {
                    noise_velocity_source.set(Some(index));
                    selected_input.set(None);
                }
                Some(InputPort::SineVelocity) => {
                    sine_velocity_source.set(Some(index));
                    selected_input.set(None);
                }
                Some(InputPort::SinePitch) => {
                    sine_pitch_source.set(Some(index));
                    selected_input.set(None);
                }
                _ => {}
            })
        };

        let on_gate_out_select = {
            let selected_input = selected_input.clone();
            let noise_gate_source = noise_gate_source.clone();
            let sine_gate_source = sine_gate_source.clone();
            Callback::from(move |()| match *selected_input {
                Some(InputPort::NoiseGate) => {
                    noise_gate_source.set(Some(index));
                    selected_input.set(None);
                }
                Some(InputPort::SineGate) => {
                    sine_gate_source.set(Some(index));
                    selected_input.set(None);
                }
                _ => {}
            })
        };

        let clock_input_hover_start = {
            let hovered_port = hovered_port.clone();
            Callback::from(move |()| hovered_port.set(Some(clock_input_port)))
        };
        let cv_hover_start = {
            let hovered_port = hovered_port.clone();
            Callback::from(move |()| hovered_port.set(Some(cv_output_port)))
        };
        let gate_hover_start = {
            let hovered_port = hovered_port.clone();
            Callback::from(move |()| hovered_port.set(Some(gate_output_port)))
        };
        let hover_end = {
            let hovered_port = hovered_port.clone();
            Callback::from(move |()| hovered_port.set(None))
        };

        html! {
            <SequencerModule
                title={format!("SEQ-{}", index + 1)}
                clock_input_connected={sequencer_clock_source[index].is_some()}
                steps={sequencer_steps[index].clone()}
                current_step={sequencer_current_steps[index]}
                clock_input_green={clock_input_green}
                clock_input_red={clock_input_red}
                cv_green={cv_green}
                cv_red={cv_red}
                gate_green={gate_green}
                gate_red={gate_red}
                on_clock_input_select={on_clock_input_select}
                on_clock_input_hover_start={clock_input_hover_start}
                on_clock_input_hover_end={hover_end.clone()}
                on_step_change={on_step_change}
                on_cv_out_select={on_cv_out_select}
                on_cv_out_hover_start={cv_hover_start}
                on_cv_out_hover_end={hover_end.clone()}
                on_gate_out_select={on_gate_out_select}
                on_gate_out_hover_start={gate_hover_start}
                on_gate_out_hover_end={hover_end}
            />
        }
    });

    let noise_velocity_green = port_green(
        PortRef::Input(InputPort::NoiseVelocity),
        *hovered_port,
        &*sequencer_clock_source,
        *noise_velocity_source,
        *noise_gate_source,
        *sine_velocity_source,
        *sine_gate_source,
        *sine_pitch_source,
    );
    let noise_velocity_red = port_red(
        PortRef::Input(InputPort::NoiseVelocity),
        *hovered_port,
        *selected_input,
        &*sequencer_clock_source,
        *noise_velocity_source,
        *noise_gate_source,
        *sine_velocity_source,
        *sine_gate_source,
        *sine_pitch_source,
    );
    let noise_gate_green = port_green(
        PortRef::Input(InputPort::NoiseGate),
        *hovered_port,
        &*sequencer_clock_source,
        *noise_velocity_source,
        *noise_gate_source,
        *sine_velocity_source,
        *sine_gate_source,
        *sine_pitch_source,
    );
    let noise_gate_red = port_red(
        PortRef::Input(InputPort::NoiseGate),
        *hovered_port,
        *selected_input,
        &*sequencer_clock_source,
        *noise_velocity_source,
        *noise_gate_source,
        *sine_velocity_source,
        *sine_gate_source,
        *sine_pitch_source,
    );
    let sine_velocity_green = port_green(
        PortRef::Input(InputPort::SineVelocity),
        *hovered_port,
        &*sequencer_clock_source,
        *noise_velocity_source,
        *noise_gate_source,
        *sine_velocity_source,
        *sine_gate_source,
        *sine_pitch_source,
    );
    let sine_velocity_red = port_red(
        PortRef::Input(InputPort::SineVelocity),
        *hovered_port,
        *selected_input,
        &*sequencer_clock_source,
        *noise_velocity_source,
        *noise_gate_source,
        *sine_velocity_source,
        *sine_gate_source,
        *sine_pitch_source,
    );
    let sine_gate_green = port_green(
        PortRef::Input(InputPort::SineGate),
        *hovered_port,
        &*sequencer_clock_source,
        *noise_velocity_source,
        *noise_gate_source,
        *sine_velocity_source,
        *sine_gate_source,
        *sine_pitch_source,
    );
    let sine_gate_red = port_red(
        PortRef::Input(InputPort::SineGate),
        *hovered_port,
        *selected_input,
        &*sequencer_clock_source,
        *noise_velocity_source,
        *noise_gate_source,
        *sine_velocity_source,
        *sine_gate_source,
        *sine_pitch_source,
    );
    let sine_pitch_green = port_green(
        PortRef::Input(InputPort::SinePitch),
        *hovered_port,
        &*sequencer_clock_source,
        *noise_velocity_source,
        *noise_gate_source,
        *sine_velocity_source,
        *sine_gate_source,
        *sine_pitch_source,
    );
    let sine_pitch_red = port_red(
        PortRef::Input(InputPort::SinePitch),
        *hovered_port,
        *selected_input,
        &*sequencer_clock_source,
        *noise_velocity_source,
        *noise_gate_source,
        *sine_velocity_source,
        *sine_gate_source,
        *sine_pitch_source,
    );

    let make_input_hover_start = |port: PortRef| {
        let hovered_port = hovered_port.clone();
        Callback::from(move |()| hovered_port.set(Some(port)))
    };
    let input_hover_end = {
        let hovered_port = hovered_port.clone();
        Callback::from(move |()| hovered_port.set(None))
    };

    let on_noise_velocity_select = {
        let selected_input = selected_input.clone();
        Callback::from(move |()| {
            selected_input.set(if *selected_input == Some(InputPort::NoiseVelocity) {
                None
            } else {
                Some(InputPort::NoiseVelocity)
            });
        })
    };
    let on_noise_gate_select = {
        let selected_input = selected_input.clone();
        Callback::from(move |()| {
            selected_input.set(if *selected_input == Some(InputPort::NoiseGate) {
                None
            } else {
                Some(InputPort::NoiseGate)
            });
        })
    };
    let on_sine_velocity_select = {
        let selected_input = selected_input.clone();
        Callback::from(move |()| {
            selected_input.set(if *selected_input == Some(InputPort::SineVelocity) {
                None
            } else {
                Some(InputPort::SineVelocity)
            });
        })
    };
    let on_sine_gate_select = {
        let selected_input = selected_input.clone();
        Callback::from(move |()| {
            selected_input.set(if *selected_input == Some(InputPort::SineGate) {
                None
            } else {
                Some(InputPort::SineGate)
            });
        })
    };
    let on_sine_pitch_select = {
        let selected_input = selected_input.clone();
        Callback::from(move |()| {
            selected_input.set(if *selected_input == Some(InputPort::SinePitch) {
                None
            } else {
                Some(InputPort::SinePitch)
            });
        })
    };

    let noise_velocity = routed_step_value(
        *noise_velocity_source,
        &*sequencer_steps,
        &*sequencer_current_steps,
    );
    let noise_gate = routed_gate_active(*noise_gate_source, &*sequencer_gate_high);
    let sine_velocity = routed_step_value(
        *sine_velocity_source,
        &*sequencer_steps,
        &*sequencer_current_steps,
    );
    let sine_pitch = routed_step_value(
        *sine_pitch_source,
        &*sequencer_steps,
        &*sequencer_current_steps,
    );
    let sine_gate = routed_gate_active(*sine_gate_source, &*sequencer_gate_high);

    html! {
        <main>
            <h1 class="title">{ "PERILLAS" }</h1>
            <MuteSwitch muted={*master_muted} onclick={on_master_mute_toggle} />
            <div class="rack">
                <ClockModule
                    bpm={*bpm}
                    on_bpm_change={on_bpm_change}
                    full_green={clock_full_green}
                    full_red={clock_full_red}
                    on_full_select={make_clock_output_select(ClockOutput::Full)}
                    on_full_hover_start={make_clock_output_hover_start(ClockOutput::Full)}
                    on_full_hover_end={clock_output_hover_end.clone()}
                    half_green={clock_half_green}
                    half_red={clock_half_red}
                    on_half_select={make_clock_output_select(ClockOutput::Half)}
                    on_half_hover_start={make_clock_output_hover_start(ClockOutput::Half)}
                    on_half_hover_end={clock_output_hover_end.clone()}
                    quarter_green={clock_quarter_green}
                    quarter_red={clock_quarter_red}
                    on_quarter_select={make_clock_output_select(ClockOutput::Quarter)}
                    on_quarter_hover_start={make_clock_output_hover_start(ClockOutput::Quarter)}
                    on_quarter_hover_end={clock_output_hover_end}
                />
                { for sequencer_nodes }
                <NoiseModule
                    master_muted={*master_muted}
                    velocity_connected={(*noise_velocity_source).is_some()}
                    velocity_amount={noise_velocity}
                    external_gate_connected={(*noise_gate_source).is_some()}
                    external_gate_active={noise_gate}
                    velocity_green={noise_velocity_green}
                    velocity_red={noise_velocity_red}
                    gate_input_green={noise_gate_green}
                    gate_input_red={noise_gate_red}
                    on_velocity_select={on_noise_velocity_select}
                    on_velocity_hover_start={make_input_hover_start(PortRef::Input(InputPort::NoiseVelocity))}
                    on_velocity_hover_end={input_hover_end.clone()}
                    on_gate_input_select={on_noise_gate_select}
                    on_gate_input_hover_start={make_input_hover_start(PortRef::Input(InputPort::NoiseGate))}
                    on_gate_input_hover_end={input_hover_end.clone()}
                />
                <SineModule
                    master_muted={*master_muted}
                    velocity_connected={(*sine_velocity_source).is_some()}
                    velocity_amount={sine_velocity}
                    external_gate_connected={(*sine_gate_source).is_some()}
                    external_gate_active={sine_gate}
                    pitch_connected={(*sine_pitch_source).is_some()}
                    pitch_amount={sine_pitch}
                    velocity_green={sine_velocity_green}
                    velocity_red={sine_velocity_red}
                    gate_input_green={sine_gate_green}
                    gate_input_red={sine_gate_red}
                    pitch_green={sine_pitch_green}
                    pitch_red={sine_pitch_red}
                    on_velocity_select={on_sine_velocity_select}
                    on_velocity_hover_start={make_input_hover_start(PortRef::Input(InputPort::SineVelocity))}
                    on_velocity_hover_end={input_hover_end.clone()}
                    on_gate_input_select={on_sine_gate_select}
                    on_gate_input_hover_start={make_input_hover_start(PortRef::Input(InputPort::SineGate))}
                    on_gate_input_hover_end={input_hover_end.clone()}
                    on_pitch_select={on_sine_pitch_select}
                    on_pitch_hover_start={make_input_hover_start(PortRef::Input(InputPort::SinePitch))}
                    on_pitch_hover_end={input_hover_end}
                />
            </div>
        </main>
    }
}
