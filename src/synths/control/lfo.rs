/// Waveform shape of the LFO cycle.
pub enum LfoShape {
    Sine,
    Triangle,
    Square,
    SampleAndHold,
}

/// Live handles to a running LFO node.
pub struct LfoHandles;

/// Start a low-frequency oscillator.
/// `rate` in Hz, `depth` normalized [0.0, 1.0].
pub fn start(_shape: LfoShape, _rate: f32, _depth: f32) -> LfoHandles {
    todo!()
}
