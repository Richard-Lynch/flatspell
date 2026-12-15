//! Browser persistence for the WebGL client. The shared save parser owns
//! validation and the menu confirms imports before replacing any progress.
use flatspell::MAX_SAVE_BYTES;
use wasm_bindgen::prelude::*;

// The bridge is defined before game startup in game/web/index.html. Catch
// browser exceptions, including blocked storage and quota exhaustion.
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_namespace = flatspellSave)]
    fn readAudio() -> Result<Option<String>, JsValue>;

    #[wasm_bindgen(catch, js_namespace = flatspellSave)]
    fn writeAudio(json: &str) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, js_namespace = flatspellSave)]
    fn load(backup: bool, limit: usize) -> Result<Option<String>, JsValue>;

    #[wasm_bindgen(catch, js_namespace = flatspellSave)]
    fn store(json: &str, backup: bool) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, js_namespace = flatspellSave)]
    fn swap(old: &str, new: &str) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, js_namespace = flatspellSave)]
    fn download(json: &str) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, js_namespace = flatspellSave)]
    fn choose(limit: usize) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, js_namespace = flatspellSave)]
    fn take() -> Result<Option<String>, JsValue>;

    #[wasm_bindgen(js_namespace = flatspellSave, js_name = hasServer)]
    pub fn has_server() -> bool;

    #[wasm_bindgen(js_namespace = flatspellSave, js_name = serverOpen)]
    pub fn server_open() -> bool;

    #[wasm_bindgen(catch, js_namespace = flatspellSave, js_name = serverSlot)]
    pub fn server_slot(json: Option<String>, limit: usize) -> Result<(), JsValue>;
}

pub fn read_audio() -> Option<String> {
    readAudio().ok().flatten()
}

pub fn write_audio(json: &str) {
    let _ = writeAudio(json);
}

pub fn read(backup: bool) -> Result<Option<String>, ()> {
    load(backup, MAX_SAVE_BYTES).map_err(|_| ())
}

pub fn write(json: &str, backup: bool) -> Result<(), ()> {
    if json.len() > MAX_SAVE_BYTES {
        return Err(());
    }
    store(json, backup).map_err(|_| ())
}

pub fn exchange(old: &str, new: &str) -> Result<(), ()> {
    if old.len() > MAX_SAVE_BYTES || new.len() > MAX_SAVE_BYTES {
        return Err(());
    }
    swap(old, new).map_err(|_| ())
}

pub fn export(json: &str) -> Result<(), ()> {
    if json.len() > MAX_SAVE_BYTES {
        return Err(());
    }
    download(json).map_err(|_| ())
}

pub fn import() -> Result<(), ()> {
    choose(MAX_SAVE_BYTES).map_err(|_| ())
}

pub fn poll() -> Option<Result<String, ()>> {
    take().map_err(|_| ()).transpose()
}
