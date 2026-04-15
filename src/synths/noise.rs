use web_sys::{wasm_bindgen::JsValue, AudioBufferSourceNode, AudioContext, GainNode};

use crate::synths::audio::register_audio_context;

pub struct NoiseHandles {
    pub ctx: AudioContext,
    pub gain: GainNode,
    pub source: AudioBufferSourceNode,
}

fn white(buf: &mut [f32]) {
    for s in buf.iter_mut() {
        *s = (js_sys::Math::random() as f32) * 2.0 - 1.0;
    }
}

// Paul Kellett's pink noise approximation
fn pink(buf: &mut [f32]) {
    let (mut b0, mut b1, mut b2, mut b3, mut b4, mut b5, mut b6) =
        (0.0_f32, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for s in buf.iter_mut() {
        let w = (js_sys::Math::random() as f32) * 2.0 - 1.0;
        b0 = 0.99886 * b0 + w * 0.0555179;
        b1 = 0.99332 * b1 + w * 0.0750759;
        b2 = 0.96900 * b2 + w * 0.1538520;
        b3 = 0.86650 * b3 + w * 0.3104856;
        b4 = 0.55000 * b4 + w * 0.5329522;
        b5 = -0.7616 * b5 - w * 0.0168980;
        *s = (b0 + b1 + b2 + b3 + b4 + b5 + b6 + w * 0.5362) * 0.11;
        b6 = w * 0.115926;
    }
}

pub fn start(pink_mode: bool, level: f32) -> Result<NoiseHandles, JsValue> {
    let ctx = AudioContext::new()?;
    register_audio_context(&ctx);
    let sample_rate = ctx.sample_rate();
    let sample_count = (sample_rate * 2.0) as usize;

    let mut samples = vec![0.0_f32; sample_count];
    if pink_mode { pink(&mut samples) } else { white(&mut samples) }

    let buffer = ctx.create_buffer(1, sample_count as u32, sample_rate)?;
    buffer.copy_to_channel(&samples, 0)?;

    let gain = ctx.create_gain()?;
    gain.gain().set_value(level);
    gain.connect_with_audio_node(&ctx.destination())?;

    let source = ctx.create_buffer_source()?;
    source.set_buffer(Some(&buffer));
    source.set_loop(true);
    source.connect_with_audio_node(&gain)?;
    source.start()?;

    Ok(NoiseHandles { ctx, gain, source })
}
