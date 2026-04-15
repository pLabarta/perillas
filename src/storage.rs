use tracing::warn;
use web_sys::window;

pub fn load_string(key: &str) -> Option<String> {
    let storage = window()?.local_storage().ok().flatten()?;
    storage.get_item(key).ok().flatten()
}

pub fn save_string(key: &str, value: &str) {
    let Some(storage) = window().and_then(|window| window.local_storage().ok().flatten()) else {
        return;
    };

    if let Err(error) = storage.set_item(key, value) {
        warn!("Failed to persist {key}: {error:?}");
    }
}

pub fn load_f32(key: &str) -> Option<f32> {
    load_string(key).and_then(|value| value.parse::<f32>().ok())
}

pub fn save_f32(key: &str, value: f32) {
    save_string(key, &value.to_string());
}
