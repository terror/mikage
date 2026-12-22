use super::*;

#[derive(Serialize)]
pub(crate) struct Model {
  id: String,
  name: &'static str,
  provider: &'static str,
}

impl Model {
  pub(crate) fn new(id: String) -> Self {
    Self {
      name: if id == "baz" { "Baz" } else { "Foo" },
      id,
      provider: "bar",
    }
  }
}
