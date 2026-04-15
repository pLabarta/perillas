/// A hold gate: HIGH while the trigger is held, LOW on release.
///
/// When fully implemented this will route a gate signal to downstream nodes
/// such as a VCA or envelope generator — open the signal path on `open()`,
/// close it on `close()`. The `GateHandles` struct will own the live audio
/// graph nodes needed to do that routing.
///
/// Currently the gate open/close lifecycle is driven by `TriggerPad`'s
/// `onopen`/`onclose` callbacks at the module layer. Implement this synth
/// when introducing VCA or envelope modules that need to be gated.
pub struct GateHandles;

pub fn open() -> GateHandles {
    todo!()
}

pub fn close(_gate: GateHandles) {
    todo!()
}
