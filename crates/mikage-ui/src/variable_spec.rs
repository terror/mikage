use super::*;

pub(crate) struct VariableSpec {
  pub(crate) add: &'static str,
  pub(crate) key: &'static str,
  pub(crate) label: &'static str,
  pub(crate) placeholder: &'static str,
  pub(crate) rule: &'static str,
  pub(crate) secret: [&'static str; 2],
  pub(crate) toggle: bool,
  pub(crate) valid: fn(&str) -> bool,
}

impl VariableSpec {
  pub(crate) const HEADER: Self = Self {
    add: "Add header",
    key: "header",
    label: "Header name",
    placeholder: "Authorization",
    rule: "header name: use letters, digits, - and _",
    secret: ["value", "Header value"],
    toggle: false,
    valid: SettingKey::header,
  };

  pub(crate) const VARIABLE: Self = Self {
    add: "Add variable",
    key: "variable",
    label: "Variable name",
    placeholder: "NAME",
    rule: "variable name: use letters, digits and _",
    secret: ["secret", "Secret value"],
    toggle: true,
    valid: SettingKey::variable,
  };
}
