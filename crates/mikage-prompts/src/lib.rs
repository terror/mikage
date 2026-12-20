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

pub use self::template::Template;

mod excerpt;
mod template;
