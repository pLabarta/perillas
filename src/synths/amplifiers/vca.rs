/// Live handles to a running VCA (voltage-controlled amplifier) node.
pub struct VcaHandles;

/// Insert a VCA into the signal chain at the given initial gain level [0.0, 1.0].
/// The level can be modulated in real time via a control signal (e.g. an envelope or LFO).
pub fn start(_level: f32) -> VcaHandles {
    todo!()
}
