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

  const BUILTIN_VARIABLE: &'static str = "MIKAGE_HARNESSES";

  pub(crate) const PATH: &'static str = "harnesses.toml";

  fn enabled() -> bool {
    true
  }

  fn harnesses(config: &str) -> Result<Vec<Harness>, toml::de::Error> {
    Ok(
      toml::from_str::<BTreeMap<HarnessName, Self>>(config)?
        .into_iter()
        .map(|(name, config)| config.into_harness(name))
        .collect(),
    )
  }

  pub(crate) fn import(path: &Utf8Path) -> Result<Vec<Change>> {
    let config =
      fs::read_to_string(path).context(error::ConfigRead { path })?;

    let builtins = Self::harnesses(Self::BUILTIN)
      .context(error::ConfigParse { path: Self::PATH })?;

    Ok(
      toml::from_str::<BTreeMap<HarnessName, HarnessOverride>>(&config)
        .context(error::ConfigParse { path })?
        .into_iter()
        .map(|(name, config)| {
          let builtin = builtins.iter().any(|harness| harness.name == name);
          config.changes(name, builtin, path)
        })
        .collect::<Result<Vec<Vec<Change>>>>()?
        .into_iter()
        .flatten()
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
    let legacy = data.join(Self::PATH);

    ensure! {
      !legacy.exists(),
      error::ConfigLegacy { path: legacy },
    }

    match env::var(Self::BUILTIN_VARIABLE) {
      Ok(path) => {
        let path = Utf8PathBuf::from(path);

        let config = fs::read_to_string(&path)
          .context(error::ConfigRead { path: &path })?;

        Self::harnesses(&config).context(error::ConfigParse { path })
      }
      Err(_) => Self::harnesses(Self::BUILTIN)
        .context(error::ConfigParse { path: Self::PATH }),
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, tempfile::TempDir};

  #[test]
  fn harnesses() {
    assert_eq!(
      HarnessConfig::harnesses(HarnessConfig::BUILTIN)
        .unwrap()
        .into_iter()
        .map(|harness| (
          harness.name.to_string(),
          harness.label,
          harness.program,
          harness.args,
        ))
        .collect::<Vec<(String, String, String, Vec<String>)>>(),
      [
        ("antigravity", "Antigravity", "agy", &["acp"][..]),
        (
          "claude-code",
          "Claude",
          "npx",
          &["-y", "@agentclientprotocol/claude-agent-acp"][..],
        ),
        (
          "codex",
          "Codex",
          "npx",
          &["-y", "@agentclientprotocol/codex-acp"][..],
        ),
        ("cursor", "Cursor", "cursor-agent", &["acp"][..]),
        ("fx", "fx", "fx", &["acp"][..]),
        (
          "kiro",
          "Kiro",
          "kiro-cli",
          &["acp", "--agent-engine=v3", "--auth-method=cli"][..],
        ),
        ("opencode", "OpenCode", "opencode", &["acp"][..]),
        ("pi", "Pi", "pi", &["--mode", "rpc"][..]),
      ]
      .map(|(name, label, program, args)| (
        name.to_owned(),
        label.to_owned(),
        program.to_owned(),
        args.iter().map(ToString::to_string).collect(),
      ))
      .to_vec(),
    );
  }

  #[test]
  fn harness() {
    assert_eq!(
      HarnessConfig::harnesses(indoc! {r#"
        [foo]
        enabled = false
        program = "bar"
        text = { args = ["baz"], program = "qux" }
        versions = { broken = "<1", limited = "<2", unsupported = "<3" }
      "#})
      .unwrap(),
      [Harness {
        args: Vec::new(),
        driver: DriverKind::Acp,
        enabled: false,
        env: BTreeMap::new(),
        exposure: Exposure::Direct,
        instructions: Instructions::Prompt,
        label: "foo".into(),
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
      }],
    );
  }

  #[test]
  fn legacy() {
    let dir = TempDir::new().unwrap();

    let data = Utf8Path::from_path(dir.path()).unwrap();

    fs::write(data.join("harnesses.toml"), "").unwrap();

    assert_eq!(
      HarnessConfig::load(data).unwrap_err().to_string(),
      format!(
        "`{data}/harnesses.toml` is no longer read: import it with \
         `mikage config import {data}/harnesses.toml`, then remove it"
      ),
    );
  }

  #[test]
  fn import() {
    let dir = TempDir::new().unwrap();

    let path = Utf8Path::from_path(dir.path()).unwrap().join("foo.toml");

    let import = |config: &str| {
      fs::write(&path, config).unwrap();
      HarnessConfig::import(&path).map_err(|error| error.to_string())
    };

    let change = |key: &str, value: SettingValue| Change {
      key: key.parse().unwrap(),
      scope: Scope::Global,
      value: Some(value),
    };

    assert_eq!(
      import(indoc! {r#"
        [codex]
        enabled = false
        env = { CODEX_HOME = "/foo", OPENAI_API_KEY = "bar" }
        text = { model = "baz" }

        [foo]
        args = ["bar"]
        label = "Foo"
        program = "baz"
      "#}),
      Ok(vec![
        change("harness.codex.enabled", SettingValue::Bool(false)),
        change("harness.codex.env.CODEX_HOME", "/foo".into()),
        change("harness.codex.secret.OPENAI_API_KEY", "bar".into()),
        change("harness.codex.text-model", "baz".into()),
        change("harness.foo.args", vec!["bar".to_owned()].into()),
        change("harness.foo.label", "Foo".into()),
        change("harness.foo.program", "baz".into()),
      ]),
    );

    assert_eq!(
      import("[foo]\nlabel = \"Foo\"\n"),
      Err(format!(
        "harness `foo` in `{path}` is not built in and has no `program`"
      )),
    );

    assert_eq!(
      import("[foo]\nenv = { BAR-BAZ = \"qux\" }\nprogram = \"bar\"\n"),
      Err(format!(
        "harness `foo` in `{path}` has an invalid environment variable name \
         `BAR-BAZ`"
      )),
    );

    assert_eq!(
      import("[foo]\ndriver = \"pi\"\n"),
      Err(format!("failed to parse `{path}`")),
    );
  }
}
