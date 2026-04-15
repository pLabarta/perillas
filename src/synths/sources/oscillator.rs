use web_sys::{wasm_bindgen::JsValue, AudioContext, GainNode, OscillatorNode, OscillatorType};

use crate::synths::audio::register_audio_context;

/// Waveform shape for the oscillator.
pub enum Waveform {
    Sine,
    Sawtooth,
    Square,
    Triangle,
}

/// Live handles to a running oscillator node.
pub struct OscillatorHandles {
    pub ctx: AudioContext,
    pub gain: GainNode,
    pub source: OscillatorNode,
}

/// Start a continuous oscillator at the given frequency (Hz) and normalized level.
pub fn start(
    waveform: Waveform,
    frequency: f32,
    level: f32,
) -> Result<OscillatorHandles, JsValue> {
    let ctx = AudioContext::new()?;
    register_audio_context(&ctx);

    let gain = ctx.create_gain()?;
    gain.gain().set_value(level);
    gain.connect_with_audio_node(&ctx.destination())?;

    let source = ctx.create_oscillator()?;
    source.set_type(match waveform {
        Waveform::Sine => OscillatorType::Sine,
        Waveform::Sawtooth => OscillatorType::Sawtooth,
        Waveform::Square => OscillatorType::Square,
        Waveform::Triangle => OscillatorType::Triangle,
    });
    source.frequency().set_value(frequency);
    source.connect_with_audio_node(&gain)?;
    source.start()?;

    Ok(OscillatorHandles { ctx, gain, source })
}
