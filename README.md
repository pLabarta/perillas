# Perilla Web

A modular browser synthesizer built with [Yew](https://yew.rs) and compiled to WASM via [Trunk](https://trunkrs.dev). Audio is produced entirely through the Web Audio API via `web-sys` — no native audio crates.

## Running

```bash
trunk serve
```

## Project structure

```
src/
  synths/                  # Audio logic only — no Yew, no UI
    noise.rs               # White / pink noise (active, used by NoiseModule)
    sources/
      oscillator.rs        # Waveform oscillator [stub]
    filters/
      biquad.rs            # Biquad filter [stub]
    triggers/
      gate.rs              # Hold gate signal [stub]
      sequencer.rs         # Step sequencer [stub]
      keyboard.rs          # Polyphonic keyboard [stub]
    control/
      lfo.rs               # Low-frequency oscillator [stub]
      envelope.rs          # ADSR envelope generator [stub]
    amplifiers/
      vca.rs               # Voltage-controlled amplifier [stub]

  ui/                      # Reusable Yew UI components — no audio logic
    panel.rs               # Module panel wrapper (header + LED + children)
    led.rs                 # LED indicator
    toggle.rs              # Two-position toggle switch
    knob.rs                # SVG rotary knob with pointer-drag
    trigger_pad.rs         # Round hold-to-open gate pad

  modules/                 # Built synth modules — compose synths + UI
    noise.rs               # NoiseModule: noise source + type toggle + level knob + gate pad

  app.rs                   # Root component, assembles the rack
  main.rs                  # Entry point and mod declarations
```

## Layer rules

| Layer | Depends on | Must not depend on |
|-------|------------|--------------------|
| `synths` | `web-sys` (Web Audio API) | `ui`, `modules`, Yew |
| `ui` | Yew | `synths`, `modules` |
| `modules` | `synths` + `ui` + Yew | — |

## Module UI rule

**Modules must only compose components from `ui/`.** No raw `<button>`, styled `<div>`, or `<svg>` elements in module files. Layout wrappers and text labels are acceptable; all interactive and visual design elements must be `ui` components.

If a control doesn't exist in `ui/` yet, create it there first, then use it in the module.

## Synth categories

| Category | Purpose | Examples |
|----------|---------|---------|
| `sources` | Signal generators | Oscillators, noise |
| `filters` | Frequency shaping | Biquad, ladder filter |
| `triggers` | Gate / note events | Gate pad, step sequencer, keyboard |
| `control` | Modulation signals | LFO, ADSR envelope |
| `amplifiers` | Volume control | VCA |

## Adding a new module

1. Add audio logic under the appropriate `src/synths/<category>/` with a `start(...) -> Handles` function.
2. Add any new UI controls to `src/ui/` as self-contained Yew components.
3. Create `src/modules/<name>.rs` — wrap everything in `<Panel>` and compose only `ui` components.
4. Declare all new files in the relevant `mod.rs` files and add the component to `app.rs`.

## Dependencies

| Crate | Purpose |
|-------|---------|
| `yew` | Component framework |
| `web-sys` | Web Audio API bindings |
| `js-sys` | `Math.random()` for noise generation |
| `tracing` / `tracing-web` | Browser console logging |
