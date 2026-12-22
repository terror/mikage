#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
  #[wasm_bindgen(js_name = postMessage, js_namespace = ["window", "parent"])]
  fn post_message(message: &str, origin: &str);
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn start() {
  mikage_ui::observe(|action| post_message(action, "/"));

  mikage_ui::run();
}
