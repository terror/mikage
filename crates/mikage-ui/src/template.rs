use super::*;

static ENVIRONMENT: LazyLock<Environment> = LazyLock::new(|| {
  let mut environment = Environment::new();

  environment.set_auto_escape_callback(|_| AutoEscape::None);

  environment.set_syntax(
    SyntaxConfig::builder()
      .keep_trailing_newline(false)
      .lstrip_blocks(true)
      .trim_blocks(true)
      .build()
      .unwrap(),
  );

  environment.set_undefined_behavior(UndefinedBehavior::Strict);

  for (name, source) in TEMPLATES {
    environment.add_template(name, source).unwrap();
  }

  environment
});

const TEMPLATES: [(&str, &str); 2] = [
  (
    "automation-instructions.txt",
    include_str!("../templates/automation-instructions.txt"),
  ),
  (
    "automation-setup.txt",
    include_str!("../templates/automation-setup.txt"),
  ),
];

pub(crate) trait Template: Serialize {
  const NAME: &'static str;

  fn render(&self) -> String {
    ENVIRONMENT
      .get_template(Self::NAME)
      .and_then(|template| template.render(Serde(self)))
      .unwrap()
  }
}
