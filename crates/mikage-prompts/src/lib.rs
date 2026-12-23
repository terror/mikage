use {
  self::excerpt::Excerpt,
  minijinja::{
    AutoEscape, Environment, UndefinedBehavior, syntax::SyntaxConfig,
    value::Serde,
  },
  serde::Serialize,
  std::{
    fmt::{self, Display, Formatter},
    sync::LazyLock,
  },
};

pub use self::{continuation::Continuation, template::Template};

mod continuation;
mod excerpt;
mod template;
