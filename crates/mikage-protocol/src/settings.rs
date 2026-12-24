use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
  values: BTreeMap<Scope, BTreeMap<SettingKey, SettingValue>>,
}

impl Settings {
  pub const HARNESS: &str = "claude-code";

  pub const REPROBE: Duration = Duration::from_mins(5);

  #[must_use]
  pub fn branch_prefix(&self, project: Option<ProjectId>) -> BranchPrefix {
    self
      .resolve(project.into(), &SettingKey::BranchPrefix)
      .and_then(|resolved| resolved.value.text()?.parse().ok())
      .unwrap_or_default()
  }

  pub(crate) fn change(
    &mut self,
    scope: Scope,
    key: &SettingKey,
    value: Option<&SettingValue>,
  ) -> Result<(), StateError> {
    let definition = key.definition();

    ensure! {
      definition.scopes.contains(&scope.into()),
      state_error::SettingScope { key: key.clone(), scope },
    }

    let Some(value) = value else {
      if let Some(values) = self.values.get_mut(&scope) {
        values.remove(key);
      }

      return Ok(());
    };

    ensure! {
      definition.kind.accepts(value),
      state_error::SettingInvalid { key: key.clone(), value: value.clone() },
    }

    let other = match key {
      SettingKey::McpCommand { server } => Some(SettingKey::McpUrl {
        server: server.clone(),
      }),
      SettingKey::McpUrl { server } => Some(SettingKey::McpCommand {
        server: server.clone(),
      }),
      _ => None,
    };

    if let Some(other) = other {
      ensure! {
        self.get(scope, &other).is_none(),
        state_error::McpTransport { key: key.clone(), other },
      }
    }

    self
      .values
      .entry(scope)
      .or_default()
      .insert(key.clone(), value.clone());

    Ok(())
  }

  #[must_use]
  pub fn config(
    &self,
    project: Option<ProjectId>,
    harness: &HarnessName,
  ) -> BTreeMap<String, String> {
    Scope::from(project)
      .chain()
      .into_iter()
      .rev()
      .flat_map(|scope| self.values(scope))
      .filter_map(|(key, value)| match key {
        SettingKey::Option {
          harness: candidate,
          option,
        } if candidate == harness => {
          Some((option.clone(), value.text()?.to_owned()))
        }
        _ => None,
      })
      .collect()
  }

  #[must_use]
  pub fn delete_logs(&self) -> Option<u64> {
    self
      .resolve(Scope::Global, &SettingKey::DeleteLogs)?
      .value
      .integer()
  }

  fn enabled(&self, project: Option<ProjectId>, key: &SettingKey) -> bool {
    self
      .resolve(project.into(), key)
      .and_then(|resolved| resolved.value.bool())
      .unwrap_or(true)
  }

  #[must_use]
  pub fn get(&self, scope: Scope, key: &SettingKey) -> Option<&SettingValue> {
    self.values.get(&scope)?.get(key)
  }

  #[must_use]
  pub fn harness(&self, project: Option<ProjectId>) -> HarnessName {
    self
      .resolve(project.into(), &SettingKey::Harness)
      .and_then(|resolved| resolved.value.text()?.parse().ok())
      .unwrap_or_else(HarnessName::default_harness)
  }

  #[must_use]
  pub fn harnesses(&self, defaults: &[HarnessInfo]) -> Vec<HarnessInfo> {
    let mut harnesses = defaults
      .iter()
      .map(|harness| (harness.name.clone(), harness.clone()))
      .collect::<BTreeMap<HarnessName, HarnessInfo>>();

    for key in self.values(Scope::Global).map(|(key, _)| key) {
      let (SettingKey::Base { harness: added }
      | SettingKey::Program { harness: added }) = key
      else {
        continue;
      };

      if harnesses.contains_key(added) {
        continue;
      }

      let base = self
        .get(
          Scope::Global,
          &SettingKey::Base {
            harness: added.clone(),
          },
        )
        .and_then(SettingValue::text)
        .and_then(|base| {
          defaults
            .iter()
            .find(|harness| harness.name.to_string() == base)
        });

      let harness = base.map_or_else(
        || HarnessInfo::local(added.clone()),
        |base| HarnessInfo {
          base: Some(base.name.clone()),
          builtin: false,
          name: added.clone(),
          ..base.clone()
        },
      );

      harnesses.insert(added.clone(), harness);
    }

    for (key, value) in self.values(Scope::Global) {
      let Some(harness) =
        key.harness().and_then(|name| harnesses.get_mut(name))
      else {
        continue;
      };

      match (key, value) {
        (SettingKey::Args { .. }, SettingValue::List(args)) => {
          harness.args.clone_from(args);
        }
        (SettingKey::Enabled { .. }, SettingValue::Bool(enabled)) => {
          harness.enabled = *enabled;
        }
        (SettingKey::Env { variable, .. }, SettingValue::Text(value)) => {
          harness.env.insert(variable.clone(), value.clone());
        }
        (SettingKey::Label { .. }, SettingValue::Text(label)) => {
          harness.label.clone_from(label);
        }
        (SettingKey::Program { .. }, SettingValue::Text(program)) => {
          harness.program.clone_from(program);
        }
        (SettingKey::Secret { variable, .. }, _) => {
          harness.secrets.insert(variable.clone());
        }
        (
          SettingKey::Args { .. }
          | SettingKey::Base { .. }
          | SettingKey::BranchPrefix
          | SettingKey::Cleanup
          | SettingKey::DeleteInactive
          | SettingKey::DeleteLogs
          | SettingKey::DeleteMerged
          | SettingKey::DeleteUnchanged
          | SettingKey::Enabled { .. }
          | SettingKey::Env { .. }
          | SettingKey::Favorites { .. }
          | SettingKey::Harness
          | SettingKey::Hidden { .. }
          | SettingKey::Keep
          | SettingKey::KeepAwake
          | SettingKey::Label { .. }
          | SettingKey::McpArgs { .. }
          | SettingKey::McpCommand { .. }
          | SettingKey::McpEnabled { .. }
          | SettingKey::McpEnv { .. }
          | SettingKey::McpHeader { .. }
          | SettingKey::McpSecret { .. }
          | SettingKey::McpUrl { .. }
          | SettingKey::Option { .. }
          | SettingKey::Program { .. }
          | SettingKey::Reprobe
          | SettingKey::SettleInactive
          | SettingKey::StartFromRemote
          | SettingKey::Suggestions
          | SettingKey::Summaries
          | SettingKey::TextHarness
          | SettingKey::TextModel { .. }
          | SettingKey::Titles,
          _,
        ) => {}
      }
    }

    harnesses
      .into_values()
      .map(|mut harness| {
        harness
          .env
          .retain(|variable, _| !harness.secrets.contains(variable));
        harness
      })
      .collect()
  }

  #[must_use]
  pub fn keep_awake(&self) -> bool {
    self.enabled(None, &SettingKey::KeepAwake)
  }

  #[must_use]
  pub fn list(&self, key: &SettingKey) -> &[String] {
    self
      .get(Scope::Global, key)
      .and_then(SettingValue::list)
      .unwrap_or_default()
  }

  #[must_use]
  pub fn mcp_servers(&self) -> Vec<McpServerInfo> {
    let mut servers = self
      .values(Scope::Global)
      .filter_map(|(key, value)| {
        let transport = match (key, value) {
          (SettingKey::McpCommand { .. }, SettingValue::Text(command)) => {
            McpTransport::Command {
              args: Vec::new(),
              command: command.clone(),
              env: BTreeMap::new(),
              secrets: BTreeSet::new(),
            }
          }
          (SettingKey::McpUrl { .. }, SettingValue::Text(url)) => {
            McpTransport::Url {
              headers: BTreeSet::new(),
              url: url.clone(),
            }
          }
          _ => return None,
        };

        let name = key.server()?.clone();

        Some((
          name.clone(),
          McpServerInfo {
            enabled: true,
            name,
            transport,
          },
        ))
      })
      .collect::<BTreeMap<McpName, McpServerInfo>>();

    for (key, value) in self.values(Scope::Global) {
      let Some(server) = key.server().and_then(|name| servers.get_mut(name))
      else {
        continue;
      };

      match (key, value, &mut server.transport) {
        (
          SettingKey::McpArgs { .. },
          SettingValue::List(list),
          McpTransport::Command { args, .. },
        ) => args.clone_from(list),
        (SettingKey::McpEnabled { .. }, SettingValue::Bool(enabled), _) => {
          server.enabled = *enabled;
        }
        (
          SettingKey::McpEnv { variable, .. },
          SettingValue::Text(value),
          McpTransport::Command { env, .. },
        ) => {
          env.insert(variable.clone(), value.clone());
        }
        (
          SettingKey::McpHeader { header, .. },
          _,
          McpTransport::Url { headers, .. },
        ) => {
          headers.insert(header.clone());
        }
        (
          SettingKey::McpSecret { variable, .. },
          _,
          McpTransport::Command { secrets, .. },
        ) => {
          secrets.insert(variable.clone());
        }
        _ => {}
      }
    }

    servers
      .into_values()
      .map(|mut server| {
        if let McpTransport::Command { env, secrets, .. } =
          &mut server.transport
        {
          env.retain(|variable, _| !secrets.contains(variable));
        }

        server
      })
      .collect()
  }

  pub(crate) fn remove(&mut self, scope: Scope) {
    self.values.remove(&scope);
  }

  #[must_use]
  pub fn reprobe(&self) -> Duration {
    self
      .resolve(Scope::Global, &SettingKey::Reprobe)
      .and_then(|resolved| resolved.value.integer())
      .map_or(Self::REPROBE, Duration::from_mins)
  }

  #[must_use]
  pub fn resolve(&self, scope: Scope, key: &SettingKey) -> Option<Resolved> {
    scope
      .chain()
      .into_iter()
      .find_map(|scope| {
        Some(Resolved {
          source: Some(scope),
          value: self.get(scope, key)?.clone(),
        })
      })
      .or_else(|| {
        Some(Resolved {
          source: None,
          value: key.definition().default_value()?,
        })
      })
  }

  #[must_use]
  pub fn resolved(&self, scope: Scope) -> BTreeMap<SettingKey, Resolved> {
    SettingKind::iter()
      .filter_map(|kind| SettingKey::new(kind, &[]))
      .chain(
        scope
          .chain()
          .into_iter()
          .flat_map(|scope| self.values(scope).map(|(key, _)| key.clone())),
      )
      .filter_map(|key| Some((key.clone(), self.resolve(scope, &key)?)))
      .collect()
  }

  #[must_use]
  pub fn rules(&self, project: Option<ProjectId>) -> Option<Rules> {
    let scope = match project {
      Some(project) => match self
        .get(Scope::Project(project), &SettingKey::Cleanup)
        .and_then(SettingValue::text)
      {
        Some("off") => return None,
        Some(_) => Scope::Project(project),
        None => Scope::Global,
      },
      None => Scope::Global,
    };

    let rules = self.worktree_rules(scope);

    rules.any().then_some(rules)
  }

  #[must_use]
  pub fn settle_inactive(&self, project: Option<ProjectId>) -> Option<u64> {
    self
      .resolve(project.into(), &SettingKey::SettleInactive)?
      .value
      .integer()
  }

  #[must_use]
  pub fn start_from_remote(&self, project: Option<ProjectId>) -> bool {
    self.enabled(project, &SettingKey::StartFromRemote)
  }

  #[must_use]
  pub fn suggestions(&self, project: Option<ProjectId>) -> bool {
    self.enabled(project, &SettingKey::Suggestions)
  }

  #[must_use]
  pub fn summaries(&self, project: Option<ProjectId>) -> bool {
    self.enabled(project, &SettingKey::Summaries)
  }

  #[must_use]
  pub fn text_harness(
    &self,
    project: Option<ProjectId>,
  ) -> Option<HarnessName> {
    self
      .resolve(project.into(), &SettingKey::TextHarness)?
      .value
      .text()?
      .parse()
      .ok()
  }

  #[must_use]
  pub fn text_model(
    &self,
    project: Option<ProjectId>,
    harness: &HarnessName,
  ) -> Option<String> {
    self
      .resolve(
        project.into(),
        &SettingKey::TextModel {
          harness: harness.clone(),
        },
      )?
      .value
      .text()
      .map(str::to_owned)
  }

  #[must_use]
  pub fn titles(&self, project: Option<ProjectId>) -> bool {
    self.enabled(project, &SettingKey::Titles)
  }

  pub fn values(
    &self,
    scope: Scope,
  ) -> impl Iterator<Item = (&SettingKey, &SettingValue)> {
    self.values.get(&scope).into_iter().flatten()
  }

  #[must_use]
  pub fn worktree_rules(&self, scope: Scope) -> Rules {
    let value = |key: SettingKey| {
      self
        .get(scope, &key)
        .cloned()
        .or_else(|| key.definition().default_value())
    };

    Rules {
      inactive: value(SettingKey::DeleteInactive)
        .as_ref()
        .and_then(SettingValue::integer),
      keep: value(SettingKey::Keep)
        .as_ref()
        .and_then(SettingValue::text)
        .and_then(Keep::find)
        .unwrap_or(Keep::Uncommitted),
      merged: value(SettingKey::DeleteMerged)
        .as_ref()
        .and_then(SettingValue::bool)
        .unwrap_or_default(),
      unchanged: value(SettingKey::DeleteUnchanged)
        .as_ref()
        .and_then(SettingValue::bool)
        .unwrap_or_default(),
    }
  }
}
