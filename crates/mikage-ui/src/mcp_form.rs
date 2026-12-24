use super::*;

#[derive(Debug, Default)]
pub(crate) struct McpForm {
  pub(crate) editing: Option<McpName>,
  pub(crate) instance: Instance,
  pub(crate) kind: McpKind,
  pub(crate) name: TextEdit,
  pub(crate) url: TextEdit,
}

impl McpForm {
  pub(crate) fn changes(
    &self,
    servers: &[McpServerInfo],
  ) -> Result<Vec<mikage_protocol::Change>, String> {
    let server = self.server(servers)?;

    let saved = servers
      .iter()
      .find(|info| info.name == server)
      .map(|info| &info.transport);

    let mut changes = Vec::new();

    let mut set = |key: SettingKey, value: Option<SettingValue>| {
      changes.push(mikage_protocol::Change {
        key,
        scope: mikage_protocol::Scope::Global,
        value,
      });
    };

    match self.kind {
      McpKind::Command => {
        let none =
          (Vec::new(), String::new(), BTreeMap::new(), BTreeSet::new());

        let (saved_args, saved_command, saved_env, saved_secrets) = match saved
        {
          Some(McpTransport::Command {
            args,
            command,
            env,
            secrets,
          }) => (args.clone(), command.clone(), env.clone(), secrets.clone()),
          Some(McpTransport::Url { .. }) | None => none,
        };

        let command = self.instance.program.text.trim();

        if command.is_empty() {
          return Err("Enter the command to run.".into());
        }

        if command != saved_command {
          set(
            SettingKey::McpCommand {
              server: server.clone(),
            },
            Some(command.into()),
          );
        }

        let args = self.instance.arguments();

        if args != saved_args {
          set(
            SettingKey::McpArgs {
              server: server.clone(),
            },
            (!args.is_empty()).then(|| args.into()),
          );
        }

        Variable::changes(
          &self.instance.variables,
          &VariableSpec::VARIABLE,
          (&saved_env, &saved_secrets),
          |variable, secret| {
            let server = server.clone();

            if secret {
              SettingKey::McpSecret { server, variable }
            } else {
              SettingKey::McpEnv { server, variable }
            }
          },
          &mut set,
        )?;
      }
      McpKind::Url => {
        let (saved_headers, saved_url) = match saved {
          Some(McpTransport::Url { headers, url }) => {
            (headers.clone(), url.clone())
          }
          Some(McpTransport::Command { .. }) | None => {
            (BTreeSet::new(), String::new())
          }
        };

        let url = self.url.text.trim();

        if !mikage_protocol::Kind::Url.accepts(&url.into()) {
          return Err("Enter an http:// or https:// URL.".into());
        }

        if url != saved_url {
          set(
            SettingKey::McpUrl {
              server: server.clone(),
            },
            Some(url.into()),
          );
        }

        Variable::changes(
          &self.instance.variables,
          &VariableSpec::HEADER,
          (&BTreeMap::new(), &saved_headers),
          |header, _| SettingKey::McpHeader {
            header,
            server: server.clone(),
          },
          &mut set,
        )?;
      }
    }

    Ok(changes)
  }

  pub(crate) fn edit(info: &McpServerInfo) -> Self {
    let (instance, kind, url) = match &info.transport {
      McpTransport::Command {
        args,
        command,
        env,
        secrets,
      } => (
        Instance {
          args: args.iter().map(TextEdit::new).collect(),
          program: TextEdit::new(command),
          variables: env
            .iter()
            .map(|(name, value)| Variable::plain(name, value))
            .chain(secrets.iter().map(|name| Variable::stored(name)))
            .collect(),
          ..Instance::default()
        },
        McpKind::Command,
        TextEdit::default(),
      ),
      McpTransport::Url { headers, url } => (
        Instance {
          variables: headers
            .iter()
            .map(|name| Variable::stored(name))
            .collect(),
          ..Instance::default()
        },
        McpKind::Url,
        TextEdit::new(url),
      ),
    };

    Self {
      editing: Some(info.name.clone()),
      instance,
      kind,
      name: TextEdit::new(info.name.to_string()),
      url,
    }
  }

  fn server(&self, servers: &[McpServerInfo]) -> Result<McpName, String> {
    if let Some(server) = &self.editing {
      return Ok(server.clone());
    }

    let name = self.name.text.trim();

    let server = name.parse::<McpName>().map_err(|error| match error {
      mikage_protocol::McpNameError::Invalid { .. } => {
        "Start the name with a lowercase letter, then use lowercase letters, \
         digits, - and _."
          .to_owned()
      }
      mikage_protocol::McpNameError::Reserved { .. } => {
        format!("`{name}` is the name of mikage's own server.")
      }
    })?;

    if servers.iter().any(|info| info.name == server) {
      return Err(format!("`{server}` already exists."));
    }

    Ok(server)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, crate::state::tests::change};

  #[test]
  fn changes() {
    let foo = McpServerInfo {
      enabled: true,
      name: "foo".parse().unwrap(),
      transport: McpTransport::Command {
        args: vec!["bar".into()],
        command: "baz".into(),
        env: [("QUX".into(), "quux".into())].into(),
        secrets: ["BOB".into()].into(),
      },
    };

    let bar = McpServerInfo {
      enabled: true,
      name: "bar".parse().unwrap(),
      transport: McpTransport::Url {
        headers: ["Foo".into(), "Qux".into()].into(),
        url: "https://bar".into(),
      },
    };

    let servers = [foo.clone(), bar.clone()];

    let mut form = McpForm::edit(&foo);

    assert_eq!(form.changes(&servers), Ok(Vec::new()));

    form.instance.program = TextEdit::new("qux");

    form.instance.args.clear();

    form.instance.variables[0].toggle();

    form.instance.variables[0].hidden = SecretInput::new("corge");

    form.instance.variables.remove(1);

    assert_eq!(
      form.changes(&servers),
      Ok(vec![
        change("mcp.foo.command", Some("qux".into())),
        change("mcp.foo.args", None),
        change("mcp.foo.secret.QUX", Some("corge".into())),
        change("mcp.foo.env.QUX", None),
        change("mcp.foo.secret.BOB", None),
      ]),
    );

    let mut form = McpForm::edit(&bar);

    assert_eq!(form.changes(&servers), Ok(Vec::new()));

    form.url = TextEdit::new("https://baz");

    form.instance.variables[0].hidden = SecretInput::new("corge");

    form.instance.variables.remove(1);

    assert_eq!(
      form.changes(&servers),
      Ok(vec![
        change("mcp.bar.url", Some("https://baz".into())),
        change("mcp.bar.header.Foo", Some("corge".into())),
        change("mcp.bar.header.Qux", None),
      ]),
    );

    let mut form = McpForm {
      name: TextEdit::new("baz"),
      ..McpForm::default()
    };

    form.instance.program = TextEdit::new("qux");

    form.instance.arg(0).text = "quux".into();

    assert_eq!(
      form.changes(&servers),
      Ok(vec![
        change("mcp.baz.command", Some("qux".into())),
        change("mcp.baz.args", Some(vec!["quux".to_owned()].into())),
      ]),
    );
  }

  #[test]
  fn errors() {
    #[track_caller]
    fn case(edit: impl FnOnce(&mut McpForm), expected: &str) {
      let mut form = McpForm {
        name: TextEdit::new("foo"),
        ..McpForm::default()
      };

      form.instance.program = TextEdit::new("bar");

      form.url = TextEdit::new("https://bar");

      edit(&mut form);

      assert_eq!(
        form.changes(&[McpServerInfo {
          enabled: true,
          name: "baz".parse().unwrap(),
          transport: McpTransport::Url {
            headers: BTreeSet::new(),
            url: "https://baz".into(),
          },
        }]),
        Err(expected.into()),
      );
    }

    case(
      |form| form.name = TextEdit::new("Foo"),
      "Start the name with a lowercase letter, then use lowercase letters, \
       digits, - and _.",
    );
    case(
      |form| form.name = TextEdit::new("mikage"),
      "`mikage` is the name of mikage's own server.",
    );
    case(
      |form| form.name = TextEdit::new("baz"),
      "`baz` already exists.",
    );
    case(
      |form| form.instance.program = TextEdit::new(" "),
      "Enter the command to run.",
    );
    case(
      |form| form.instance.variables = vec![Variable::plain("0", "")],
      "`0` is not a variable name: use letters, digits and _.",
    );
    case(
      |form| {
        form.instance.variables =
          vec![Variable::plain("BAR", ""), Variable::plain("BAR", "")];
      },
      "`BAR` is set twice.",
    );
    case(
      |form| form.instance.variables = vec![Variable::stored("BAR")],
      "Enter a value for `BAR`.",
    );
    case(
      |form| {
        form.kind = McpKind::Url;
        form.url = TextEdit::new("bar");
      },
      "Enter an http:// or https:// URL.",
    );
    case(
      |form| {
        form.kind = McpKind::Url;
        form.instance.variables = vec![Variable::stored("Bar:")];
      },
      "`Bar:` is not a header name: use letters, digits, - and _.",
    );
    case(
      |form| {
        form.kind = McpKind::Url;
        form.instance.variables = vec![Variable::stored("Bar")];
      },
      "Enter a value for `Bar`.",
    );
  }
}
