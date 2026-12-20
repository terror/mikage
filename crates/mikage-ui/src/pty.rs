use super::*;

#[cfg(not(target_arch = "wasm32"))]
use self::boxed::Boxed;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use self::native::Pty;
#[cfg(target_arch = "wasm32")]
pub(crate) use self::stub::Pty;

#[cfg(not(target_arch = "wasm32"))]
mod boxed;
#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(target_arch = "wasm32")]
mod stub;

#[cfg(not(target_arch = "wasm32"))]
type BoxError = Box<dyn std::error::Error + Send + Sync>;
