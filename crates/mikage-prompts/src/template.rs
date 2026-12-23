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

  environment.add_filter("excerpt", |text: &str, max: usize| {
    Excerpt(text, max).to_string()
  });

  environment.add_filter("fence", |text: &str| {
    let longest = text
      .split(|character| character != '`')
      .map(str::len)
      .max()
      .unwrap_or_default();

    "`".repeat(3.max(longest + 1))
  });

  environment.add_filter("trim_end", |text: &str| text.trim_end().to_owned());

  for (name, source) in TEMPLATES {
    environment.add_template(name, source).unwrap();
  }

  environment
});

const TEMPLATES: [(&str, &str); 11] = [
  (
    "automation-instructions.txt",
    include_str!("../templates/automation-instructions.txt"),
  ),
  (
    "automation-setup.txt",
    include_str!("../templates/automation-setup.txt"),
  ),
  (
    "commit-prompt.txt",
    include_str!("../templates/commit-prompt.txt"),
  ),
  ("continue.txt", include_str!("../templates/continue.txt")),
  ("handoff.txt", include_str!("../templates/handoff.txt")),
  (
    "instructions.txt",
    include_str!("../templates/instructions.txt"),
  ),
  (
    "pull-request-prompt.txt",
    include_str!("../templates/pull-request-prompt.txt"),
  ),
  (
    "review-comment.txt",
    include_str!("../templates/review-comment.txt"),
  ),
  (
    "suggestion-prompt.txt",
    include_str!("../templates/suggestion-prompt.txt"),
  ),
  (
    "summary-prompt.txt",
    include_str!("../templates/summary-prompt.txt"),
  ),
  (
    "title-prompt.txt",
    include_str!("../templates/title-prompt.txt"),
  ),
];

pub trait Template: Serialize {
  const NAME: &'static str;

  fn render(&self) -> String {
    ENVIRONMENT
      .get_template(Self::NAME)
      .and_then(|template| template.render(Serde(self)))
      .unwrap()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn templates() {
    let mut files = std::fs::read_dir("templates")
      .unwrap()
      .map(|entry| entry.unwrap().file_name().into_string().unwrap())
      .collect::<Vec<String>>();

    files.sort();

    assert_eq!(
      ENVIRONMENT
        .templates()
        .map(|(name, _)| name)
        .collect::<Vec<&str>>(),
      files,
    );
  }
}
