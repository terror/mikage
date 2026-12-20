use super::*;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use self::ghostty::Vt;
#[cfg(target_arch = "wasm32")]
pub(crate) use self::stub::Vt;

#[cfg(not(target_arch = "wasm32"))]
mod ghostty;
#[cfg(target_arch = "wasm32")]
mod stub;
