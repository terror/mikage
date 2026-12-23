use super::*;

#[derive(Debug, Default)]
pub(crate) struct McpForm {
  pub(crate) editing: Option<McpName>,
  pub(crate) instance: Instance,
  pub(crate) kind: McpKind,
  pub(crate) name: TextEdit,
  pub(crate) phase: FormPhase,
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

    let mut seen = BTreeSet::new();

    let mut named = |variable: &Variable, valid: fn(&str) -> bool, kind| {
      let name = variable.name.text.trim();

      if name.is_empty() {
        return Ok(None);
      }

      if !valid(name) {
        return Err(format!("`{name}` is not a {kind}."));
      }

      if !seen.insert(name.to_owned()) {
        return Err(format!("`{name}` is set twice."));
      }

      Ok(Some(name.to_owned()))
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

        let args = self
          .instance
          .args
          .iter()
          .map(|arg| arg.text.clone())
          .filter(|arg| !arg.is_empty())
          .collect::<Vec<String>>();

        if args != saved_args {
          set(
            SettingKey::McpArgs {
              server: server.clone(),
            },
            (!args.is_empty()).then(|| args.into()),
          );
        }

        for variable in &self.instance.variables {
          let Some(name) = named(
            variable,
            SettingKey::variable,
            "variable name: use letters, digits and _",
          )?
          else {
            continue;
          };

          let env = SettingKey::McpEnv {
            server: server.clone(),
            variable: name.clone(),
          };

          let secret = SettingKey::McpSecret {
            server: server.clone(),
            variable: name.clone(),
          };

          if variable.secret {
            let value = variable.hidden.expose_secret(str::to_owned);

            if !value.is_empty() {
              set(secret, Some(value.into()));
            } else if !saved_secrets.contains(&name) {
              return Err(format!("Enter a value for `{name}`."));
            }

            if saved_env.contains_key(&name) {
              set(env, None);
            }
          } else {
            if saved_env.get(&name) != Some(&variable.value.text) {
              set(env, Some(variable.value.text.clone().into()));
            }

            if saved_secrets.contains(&name) {
              set(secret, None);
            }
          }
        }

        for variable in saved_env.keys().filter(|name| !seen.contains(*name)) {
          set(
            SettingKey::McpEnv {
              server: server.clone(),
              variable: variable.clone(),
            },
            None,
          );
        }

        for variable in
          saved_secrets.iter().filter(|name| !seen.contains(*name))
        {
          set(
            SettingKey::McpSecret {
              server: server.clone(),
              variable: variable.clone(),
            },
            None,
          );
        }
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

        for variable in &self.instance.variables {
          let Some(name) = named(
            variable,
            SettingKey::header,
            "header name: use letters, digits, - and _",
          )?
          else {
            continue;
          };

          let value = variable.hidden.expose_secret(str::to_owned);

          if !value.is_empty() {
            set(
              SettingKey::McpHeader {
                header: name,
                server: server.clone(),
              },
              Some(value.into()),
            );
          } else if !saved_headers.contains(&name) {
            return Err(format!("Enter a value for `{name}`."));
          }
        }

        for header in saved_headers.iter().filter(|name| !seen.contains(*name))
        {
          set(
            SettingKey::McpHeader {
              header: header.clone(),
              server: server.clone(),
            },
            None,
          );
        }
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
      phase: FormPhase::Editing,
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
  use super::*;

  fn change(key: &str, value: Option<SettingValue>) -> mikage_protocol::Change {
    mikage_protocol::Change {
      key: key.parse().unwrap(),
      scope: mikage_protocol::Scope::Global,
      value,
    }
  }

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
