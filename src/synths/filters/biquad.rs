/// Filter topology exposed by the Web Audio BiquadFilterNode.
pub enum FilterType {
    LowPass,
    HighPass,
    BandPass,
    Notch,
    LowShelf,
    HighShelf,
    Peaking,
}

/// Live handles to a running biquad filter node.
pub struct BiquadHandles;

/// Insert a biquad filter into the signal chain.
/// `frequency` in Hz, `q` is the resonance (quality factor).
pub fn start(_filter_type: FilterType, _frequency: f32, _q: f32) -> BiquadHandles {
    todo!()
}
