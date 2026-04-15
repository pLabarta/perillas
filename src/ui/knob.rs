use std::cell::RefCell;
use std::f64::consts::PI;
use std::rc::Rc;

use yew::prelude::*;

use crate::ui::param_wrap::ParamWrap;
use crate::ui::pointer;

#[derive(Properties, PartialEq)]
pub struct KnobProps {
    /// Normalized value in [0.0, 1.0].
    pub value: f32,
    pub onchange: Callback<f32>,
    #[prop_or_default]
    pub label: AttrValue,
}

// Knob sweep: 270° clockwise, starting at 7 o'clock (120° in SVG coords).
const START: f64 = PI * 2.0 / 3.0;
const SWEEP: f64 = PI * 3.0 / 2.0;

fn track_path(level: f32, full: bool) -> String {
    let (cx, cy, r) = (50.0_f64, 50.0_f64, 36.0_f64);
    let end_level = if full { 1.0_f32 } else { level };
    let end_angle = START + (end_level as f64) * SWEEP;

    let sx = cx + r * START.cos();
    let sy = cy + r * START.sin();
    let ex = cx + r * end_angle.cos();
    let ey = cy + r * end_angle.sin();
    let large = if full || level > 2.0 / 3.0 { 1 } else { 0 };

    format!("M {sx:.2} {sy:.2} A {r:.1} {r:.1} 0 {large} 1 {ex:.2} {ey:.2}")
}

fn indicator(level: f32) -> Html {
    let (cx, cy) = (50.0_f64, 50.0_f64);
    let angle = START + (level as f64) * SWEEP;
    let (x1, y1) = (cx + 16.0 * angle.cos(), cy + 16.0 * angle.sin());
    let (x2, y2) = (cx + 29.0 * angle.cos(), cy + 29.0 * angle.sin());
    html! {
        <line
            x1={format!("{x1:.2}")} y1={format!("{y1:.2}")}
            x2={format!("{x2:.2}")} y2={format!("{y2:.2}")}
            stroke="white" stroke-width="3" stroke-linecap="round"
        />
    }
}

#[component]
pub fn Knob(props: &KnobProps) -> Html {
    // Stores (pointer_start_y, value_at_start) for the current drag gesture.
    let drag: Rc<RefCell<Option<(i32, f32)>>> = use_mut_ref(|| None);

    let value = props.value;
    let onchange = props.onchange.clone();

    let on_pointer_down = {
        let drag = drag.clone();
        Callback::from(move |e: PointerEvent| {
            pointer::capture(&e);
            *drag.borrow_mut() = Some((e.client_y(), value));
        })
    };

    let on_pointer_move = {
        let drag = drag.clone();
        let onchange = onchange.clone();
        Callback::from(move |e: PointerEvent| {
            if let Some((start_y, start_val)) = *drag.borrow() {
                let delta = (start_y - e.client_y()) as f32 / 180.0;
                onchange.emit((start_val + delta).clamp(0.0, 1.0));
            }
        })
    };

    let on_pointer_up = {
        let drag = drag.clone();
        Callback::from(move |_: PointerEvent| {
            *drag.borrow_mut() = None;
        })
    };

    html! {
        <ParamWrap label={props.label.clone()}>
            <svg
                class="knob"
                viewBox="0 0 100 100"
                onpointerdown={on_pointer_down}
                onpointermove={on_pointer_move}
                onpointerup={on_pointer_up}
            >
                <path d={track_path(1.0, true)} stroke="#2a2a2a" stroke-width="5"
                      fill="none" stroke-linecap="round" />
                if value > 0.005 {
                    <path d={track_path(value, false)} stroke="white" stroke-width="5"
                          fill="none" stroke-linecap="round" />
                }
                { indicator(value) }
                <circle cx="50" cy="50" r="18" fill="#111" stroke="#333" stroke-width="1.5" />
                <circle cx="50" cy="50" r="5" fill="#222" stroke="#555" stroke-width="1" />
            </svg>
        </ParamWrap>
    }
}
