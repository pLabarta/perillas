/// ADSR envelope parameters, all times in seconds.
pub struct EnvelopeParams {
    pub attack: f32,
    pub decay: f32,
    /// Sustain level, normalized [0.0, 1.0].
    pub sustain: f32,
    pub release: f32,
}

/// Live handles to a running envelope generator node.
pub struct EnvelopeHandles;

/// Instantiate an ADSR envelope generator ready to be triggered.
pub fn start(_params: EnvelopeParams) -> EnvelopeHandles {
    todo!()
}
