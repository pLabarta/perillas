/// A fixed-length step sequencer that emits gate pulses on active steps.
pub struct SequencerHandles;

/// Start a step sequencer.
/// `steps` is a boolean slice where `true` = active step.
/// `bpm` sets the playback tempo.
pub fn start(_steps: &[bool], _bpm: f32) -> SequencerHandles {
    todo!()
}
