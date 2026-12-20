use super::*;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct HarnessConfig {
  #[serde(default)]
  args: Vec<String>,
  #[serde(default)]
  driver: DriverKind,
  #[serde(default = "HarnessConfig::enabled")]
  enabled: bool,
  #[serde(default)]
  env: BTreeMap<String, String>,
  #[serde(default)]
  exposure: Exposure,
  #[serde(default)]
  instructions: Instructions,
  label: Option<String>,
  program: String,
  text: Option<TextCommand>,
  #[serde(default)]
  versions: Versions,
}

impl HarnessConfig {
  const BUILTIN: &'static str = include_str!("../harnesses.toml");

  const PATH: &'static str = "harnesses.toml";

  fn enabled() -> bool {
    true
  }

  fn harnesses(config: Option<&str>) -> Result<Vec<Harness>, toml::de::Error> {
    let mut harnesses =
      toml::from_str::<BTreeMap<HarnessName, Self>>(Self::BUILTIN)?;

    if let Some(config) = config {
      harnesses.extend(toml::from_str::<BTreeMap<HarnessName, Self>>(config)?);
    }

    Ok(
      harnesses
        .into_iter()
        .map(|(name, config)| config.into_harness(name))
        .collect(),
    )
  }

  fn into_harness(self, name: HarnessName) -> Harness {
    let Self {
      args,
      driver,
      enabled,
      env,
      exposure,
      instructions,
      label,
      program,
      text,
      versions,
    } = self;

    Harness {
      args,
      driver,
      enabled,
      env,
      exposure,
      instructions,
      label: label.unwrap_or_else(|| name.to_string()),
      name,
      program,
      text,
      versions,
    }
  }

  pub(crate) fn load(data: &Utf8Path) -> Result<Vec<Harness>> {
    let path = data.join(Self::PATH);

    let config = match fs::read_to_string(&path) {
      Ok(config) => Some(config),
      Err(error) if error.kind() == io::ErrorKind::NotFound => None,
      Err(source) => return Err(source).context(error::ConfigRead { path }),
    };

    Self::harnesses(config.as_deref()).context(error::ConfigParse { path })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc};

  #[test]
  fn harnesses() {
    #[track_caller]
    fn case(config: Option<&str>, expected: &[(&str, &str, &[&str])]) {
      assert_eq!(
        HarnessConfig::harnesses(config)
          .unwrap()
          .into_iter()
          .map(|harness| (
            harness.name.to_string(),
            harness.program,
            harness.args,
          ))
          .collect::<Vec<(String, String, Vec<String>)>>(),
        expected
          .iter()
          .map(|(name, program, args)| (
            (*name).to_string(),
            (*program).to_string(),
            args.iter().map(ToString::to_string).collect(),
          ))
          .collect::<Vec<(String, String, Vec<String>)>>(),
      );
    }

    let builtin = [
      ("antigravity", "agy", &["acp"][..]),
      (
        "claude-code",
        "npx",
        &["-y", "@agentclientprotocol/claude-agent-acp"][..],
      ),
      (
        "codex",
        "npx",
        &["-y", "@agentclientprotocol/codex-acp"][..],
      ),
      ("cursor", "cursor-agent", &["acp"][..]),
      ("fx", "fx", &["acp"][..]),
      (
        "kiro",
        "kiro-cli",
        &["acp", "--agent-engine=v3", "--auth-method=cli"][..],
      ),
      ("opencode", "opencode", &["acp"][..]),
      ("pi", "pi", &["--mode", "rpc"][..]),
    ];

    case(None, &builtin);

    case(
      Some(
        "[codex]\nprogram = \"foo\"\n\n[bar]\nargs = [\"baz\"]\nprogram = \"qux\"\n",
      ),
      &[
        builtin[0],
        ("bar", "qux", &["baz"]),
        builtin[1],
        ("codex", "foo", &[]),
        builtin[3],
        builtin[4],
        builtin[5],
        builtin[6],
        builtin[7],
      ],
    );
  }

  #[test]
  fn harness() {
    assert_eq!(
      HarnessConfig::harnesses(Some(indoc! {r#"
        [foo]
        enabled = false
        label = "Foo"
        program = "bar"
        text = { args = ["baz"], program = "qux" }
        versions = { broken = "<1", limited = "<2", unsupported = "<3" }
      "#}))
      .unwrap()
      .into_iter()
      .find(|harness| harness.name == "foo".parse().unwrap())
      .unwrap(),
      Harness {
        args: Vec::new(),
        driver: DriverKind::Acp,
        enabled: false,
        env: BTreeMap::new(),
        exposure: Exposure::Direct,
        instructions: Instructions::Prompt,
        label: "Foo".into(),
        name: "foo".parse().unwrap(),
        program: "bar".into(),
        text: Some(TextCommand {
          args: vec!["baz".into()],
          model: None,
          program: "qux".into(),
        }),
        versions: Versions {
          broken: Some("<1".parse().unwrap()),
          limited: Some("<2".parse().unwrap()),
          unsupported: Some("<3".parse().unwrap()),
        },
      },
    );

    assert_eq!(
      HarnessConfig::harnesses(Some("[foo]\nprogram = \"bar\"\n"))
        .unwrap()
        .into_iter()
        .map(|harness| (
          harness.name.to_string(),
          harness.label,
          harness.enabled
        ))
        .collect::<Vec<(String, String, bool)>>(),
      [
        ("antigravity", "Antigravity"),
        ("claude-code", "Claude"),
        ("codex", "Codex"),
        ("cursor", "Cursor"),
        ("foo", "foo"),
        ("fx", "fx"),
        ("kiro", "Kiro"),
        ("opencode", "OpenCode"),
        ("pi", "Pi"),
      ]
      .map(|(name, label)| (name.to_owned(), label.to_owned(), true)),
    );
  }

  #[test]
  fn harnesses_error() {
    assert_eq!(
      HarnessConfig::harnesses(Some("[foo]\nbar = 1\n"))
        .unwrap_err()
        .message(),
      "unknown field `bar`, expected one of `args`, `driver`, `enabled`, `env`, `exposure`, `instructions`, `label`, `program`, `text`, `versions`",
    );
  }
}
