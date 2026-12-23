use super::*;

pub(crate) struct Harnesses {
  builtins: Vec<Harness>,
  data: Utf8PathBuf,
  driver: Box<dyn Driver>,
  log: Arc<Log>,
  secrets: Mutex<Secrets>,
}

impl Harnesses {
  const WRITE_TIMEOUT: Duration = Duration::from_secs(60);

  fn all(&self, settings: &Settings) -> Vec<Harness> {
    let secrets = self.secrets.lock().unwrap();

    self
      .infos(settings)
      .into_iter()
      .map(|harness| self.instance(harness, &secrets))
      .collect()
  }

  fn builtin(&self, name: &str) -> bool {
    self
      .builtins
      .iter()
      .any(|harness| harness.name.to_string() == name)
  }

  pub(crate) fn builtins(&self) -> Vec<HarnessInfo> {
    self
      .builtins
      .iter()
      .map(|harness| HarnessInfo {
        args: harness.args.clone(),
        base: None,
        builtin: true,
        enabled: harness.enabled,
        env: harness.env.clone(),
        label: harness.label.clone(),
        name: harness.name.clone(),
        program: harness.program.clone(),
        secrets: BTreeSet::new(),
      })
      .collect()
  }

  pub(crate) fn check(self: &Arc<Self>, harness: Harness) {
    let previous = self.log.read().harnesses().get(&harness.name).cloned();

    self.log.record(&Event::HarnessProbed {
      harness: harness.name.clone(),
      probe: Probe {
        message: None,
        status: ProbeStatus::Checking,
        ..previous.unwrap_or_else(|| Probe::new(ProbeStatus::Checking))
      },
    });

    let harnesses = self.clone();

    tokio::spawn(async move {
      let probe = harnesses.inspect(&harness).await;

      harnesses.checked(&harness, probe);
    });
  }

  pub(crate) fn checked(&self, harness: &Harness, probe: Probe) {
    let recorded = self.log.commit(|state| {
      let current = self.all(state.settings()).contains(harness);

      let changed = state.harnesses().get(&harness.name) != Some(&probe);

      let event = (current && changed).then(|| Event::HarnessProbed {
        harness: harness.name.clone(),
        probe,
      });

      Ok(Commit::new().events(event))
    });

    if let Err(error) = recorded {
      eprintln!(
        "error: failed to record the check of harness `{}`: {}",
        harness.name,
        ErrorChain(&error)
      );
    }
  }

  pub(crate) fn configure(self: &Arc<Self>, changes: Vec<Change>) -> Result {
    let before = self.list();

    let mut secrets = Vec::new();

    let mut events = Vec::new();

    for mut change in changes {
      let harness = match (&change.key, &change.value) {
        (SettingKey::Option { harness, .. }, _) => Some(harness.clone()),
        (SettingKey::Harness, Some(value)) => {
          value.text().and_then(|name| name.parse().ok())
        }
        _ => None,
      };

      if let Some(harness) = harness {
        ensure! {
          before.iter().any(|candidate| candidate.name == harness),
          error::HarnessNotFound { name: harness },
        }
      }

      if let SettingKey::Base { harness } = &change.key {
        ensure! {
          !self.builtin(&harness.to_string()),
          error::HarnessBuiltIn { name: harness.clone() },
        }

        if let Some(base) = change.value.as_ref().and_then(SettingValue::text) {
          ensure! {
            self.builtin(base),
            error::HarnessNotBuiltIn { name: base },
          }
        }
      }

      if let Some((owner, name)) = SecretOwner::of(&change.key) {
        let value = change
          .value
          .as_ref()
          .map(|value| {
            value
              .text()
              .map(str::to_owned)
              .context(error::SettingSecret {
                key: change.key.clone(),
              })
          })
          .transpose()?;

        secrets.push((owner, name.to_owned(), value.clone()));

        change.value = value.is_some().then_some(SettingValue::Bool(true));
      }

      events.push(Event::from(change));
    }

    self.log.commit(|state| {
      if !secrets.is_empty() {
        let mut state = state.clone();

        for event in &events {
          state.apply(event)?;
        }

        self.set_secrets(secrets)?;
      }

      Ok(Commit::new().events(events))
    })?;

    self.refresh_changed(&before);

    Ok(())
  }

  pub(crate) async fn generate(
    &self,
    harness: &Harness,
    project: ProjectId,
    prompt: String,
    timeout: Duration,
  ) -> Result<String> {
    let model = self
      .log
      .read()
      .settings()
      .text_model(Some(project), &harness.name);

    let generation = Generation {
      model,
      prompt,
      timeout,
    };

    Ok(self.driver.generate(harness, generation).await?)
  }

  pub(crate) fn generator(
    &self,
    settings: &Settings,
    thread: &Thread,
  ) -> Option<Harness> {
    let name = settings
      .text_harness(Some(thread.project))
      .or_else(|| thread.harness.clone())
      .unwrap_or_else(|| settings.harness(Some(thread.project)));

    let harnesses = self.all(settings);

    let usable = harnesses.iter().filter(|harness| harness.enabled);

    usable
      .clone()
      .find(|harness| harness.name == name)
      .or_else(|| usable.clone().next())
      .cloned()
  }

  pub(crate) fn get(
    &self,
    settings: &Settings,
    name: &HarnessName,
  ) -> Result<Harness> {
    let harness = self
      .all(settings)
      .into_iter()
      .find(|candidate| candidate.name == *name)
      .context(error::HarnessNotFound { name: name.clone() })?;

    ensure! {
      harness.enabled,
      error::HarnessDisabled { name: name.clone() },
    }

    Ok(harness)
  }

  pub(crate) fn infos(&self, settings: &Settings) -> Vec<HarnessInfo> {
    settings.harnesses(&self.builtins())
  }

  async fn inspect(&self, harness: &Harness) -> Probe {
    let probe = self.driver.probe(harness).await;

    Probe {
      support: harness.versions.support(probe.version.as_deref()),
      ..probe
    }
  }

  fn instance(&self, info: HarnessInfo, secrets: &Secrets) -> Harness {
    let HarnessInfo {
      args,
      base,
      builtin,
      enabled,
      mut env,
      label,
      name,
      program,
      secrets: variables,
    } = info;

    let owner = SecretOwner::Harness(name.clone());

    env.extend(variables.into_iter().filter_map(|variable| {
      let value = secrets.get(&owner, &variable)?.to_owned();
      Some((variable, value))
    }));

    let template =
      if builtin { Some(&name) } else { base.as_ref() }.and_then(|template| {
        self
          .builtins
          .iter()
          .find(|harness| harness.name == *template)
      });

    match template {
      Some(template) => Harness {
        args,
        enabled,
        env,
        label,
        name,
        program,
        ..template.clone()
      },
      None => Harness {
        args,
        driver: DriverKind::Acp,
        enabled,
        env,
        exposure: Exposure::Direct,
        instructions: Instructions::Prompt,
        label,
        name,
        program,
        text: None,
        versions: Versions::default(),
      },
    }
  }

  pub(crate) fn list(&self) -> Vec<Harness> {
    self.all(self.log.read().settings())
  }

  pub(crate) fn load(
    data: &Utf8Path,
    builtins: Vec<Harness>,
    driver: impl Driver,
    log: Arc<Log>,
  ) -> Result<Self> {
    Ok(Self {
      builtins,
      data: data.into(),
      driver: Box::new(driver),
      log,
      secrets: Mutex::new(Secrets::load(data)?),
    })
  }

  pub(crate) async fn open(&self, session: OpenSession) -> Result<Opened> {
    let harness = session.harness.name.clone();

    let opened = self.driver.open(session).await;

    if let Err(mikage_provider::Error::Unauthenticated { .. }) = &opened {
      self.unauthenticated(&harness)?;
    }

    Ok(opened?)
  }

  pub(crate) async fn recheck(self: &Arc<Self>) {
    let mut probes = JoinSet::new();

    for harness in self.list().into_iter().filter(|harness| harness.enabled) {
      let harnesses = self.clone();

      probes.spawn(async move {
        let probe = harnesses.inspect(&harness).await;
        (harness, probe)
      });
    }

    while let Some(Ok((harness, probe))) = probes.join_next().await {
      self.checked(&harness, probe);
    }
  }

  fn refresh(self: &Arc<Self>, harness: Harness) {
    if harness.enabled {
      self.check(harness);
    } else {
      self.log.record(&Event::HarnessProbed {
        harness: harness.name,
        probe: Probe::new(ProbeStatus::Disabled),
      });
    }
  }

  fn refresh_changed(self: &Arc<Self>, before: &[Harness]) {
    let after = self.list();

    for harness in before {
      let removed =
        !after.iter().any(|candidate| candidate.name == harness.name);

      let probed = self.log.read().harnesses().contains_key(&harness.name);

      if removed && probed {
        self.log.record(&Event::HarnessRemoved {
          harness: harness.name.clone(),
        });
      }
    }

    for harness in after {
      if !before.contains(&harness) {
        self.refresh(harness);
      }
    }
  }

  pub(crate) fn reprobe(
    self: &Arc<Self>,
    harness: Option<&HarnessName>,
  ) -> Result {
    match harness {
      Some(harness) => {
        let harness = self.get(self.log.read().settings(), harness)?;
        self.check(harness);
      }
      None => {
        for harness in self.list().into_iter().filter(|harness| harness.enabled)
        {
          self.check(harness);
        }
      }
    }

    Ok(())
  }

  pub(crate) fn servers(&self, settings: &Settings) -> Vec<McpServer> {
    let secrets = self.secrets.lock().unwrap();

    let stored = |owner: SecretOwner, names: BTreeSet<String>| {
      names
        .into_iter()
        .filter_map(|name| {
          let value = secrets.get(&owner, &name)?.to_owned();
          Some((name, value))
        })
        .collect::<Vec<(String, String)>>()
    };

    settings
      .mcp_servers()
      .into_iter()
      .filter(|server| server.enabled)
      .map(
        |McpServerInfo {
           name, transport, ..
         }| match transport {
          McpTransport::Command {
            args,
            command,
            mut env,
            secrets: variables,
          } => {
            env.extend(stored(SecretOwner::McpEnv(name.clone()), variables));

            McpServer::Stdio {
              args,
              command,
              env,
              name,
            }
          }
          McpTransport::Url { headers, url } => McpServer::Http {
            headers: stored(SecretOwner::McpHeader(name.clone()), headers)
              .into_iter()
              .collect(),
            name,
            url,
          },
        },
      )
      .collect()
  }

  fn set_secrets(
    &self,
    secrets: Vec<(SecretOwner, String, Option<String>)>,
  ) -> Result {
    let mut stored = self.secrets.lock().unwrap();

    let mut updated = stored.clone();

    for (owner, name, value) in secrets {
      updated.set(&owner, &name, value);
    }

    updated.save(&self.data)?;

    *stored = updated;

    Ok(())
  }

  pub(crate) fn sign_in(
    self: &Arc<Self>,
    name: &HarnessName,
    method: &str,
  ) -> Result {
    let harness = self.get(self.log.read().settings(), name)?;

    let previous = self
      .log
      .read()
      .harnesses()
      .get(name)
      .filter(|probe| {
        probe.auth.iter().any(|candidate| {
          candidate.id == method && candidate.kind == AuthKind::Agent
        })
      })
      .cloned()
      .context(error::SignInMethodNotFound {
        harness: name.clone(),
        method,
      })?;

    self.log.record(&Event::HarnessProbed {
      harness: name.clone(),
      probe: Probe {
        message: None,
        status: ProbeStatus::Checking,
        ..previous.clone()
      },
    });

    let harnesses = self.clone();

    let method = method.to_owned();

    tokio::spawn(async move {
      let probe = match harnesses.driver.sign_in(harness.clone(), method).await
      {
        Ok(()) => harnesses.inspect(&harness).await,
        Err(error) => Probe {
          message: Some(ErrorChain(&error).to_string()),
          ..previous
        },
      };

      harnesses.checked(&harness, probe);
    });

    Ok(())
  }

  fn unauthenticated(&self, harness: &HarnessName) -> Result {
    let probe = self.log.read().harnesses().get(harness).cloned();

    self.log.append(Event::HarnessProbed {
      harness: harness.clone(),
      probe: Probe {
        auth: probe.map_or_default(|probe| probe.auth),
        ..Probe::new(ProbeStatus::Unauthenticated)
      },
    })
  }

  pub(crate) fn watch(self: &Arc<Self>) {
    let harnesses = self.clone();

    tokio::spawn(async move {
      let mut state = harnesses.log.watch();

      loop {
        let period = state.borrow_and_update().settings().reprobe();

        let changed = async {
          state
            .wait_for(|state| state.settings().reprobe() != period)
            .await
            .is_ok()
        };

        tokio::select! {
          () = tokio::time::sleep(period) => harnesses.recheck().await,
          changed = changed => {
            if !changed {
              break;
            }
          }
        }
      }
    });

    for harness in self.list() {
      self.refresh(harness);
    }
  }

  pub(crate) async fn write(
    &self,
    thread: &Thread,
    prompt: String,
  ) -> Result<String> {
    let harness = self
      .generator(self.log.read().settings(), thread)
      .context(error::GeneratorMissing)?;

    self
      .generate(&harness, thread.project, prompt, Self::WRITE_TIMEOUT)
      .await
  }
}

#[cfg(test)]
mod tests {
  use {super::*, mikage_provider_acp::fake::Fake, tempfile::TempDir};

  #[test]
  fn set_secrets() {
    let dir = TempDir::new().unwrap();

    let data = Utf8Path::from_path(dir.path()).unwrap();

    let harnesses = Harnesses::load(
      data,
      Vec::new(),
      Fake::acp(),
      Arc::new(Log::open(&data.join("foo")).unwrap()),
    )
    .unwrap();

    let foo = SecretOwner::Harness("foo".parse().unwrap());

    let set = |value: &str| {
      harnesses.set_secrets(vec![(
        foo.clone(),
        "BAR".into(),
        Some(value.into()),
      )])
    };

    set("baz").unwrap();

    std::fs::create_dir(data.join("secrets.json.tmp")).unwrap();

    assert_eq!(
      set("qux").unwrap_err().to_string(),
      format!("failed to access secrets at `{data}/secrets.json`"),
    );

    assert_eq!(
      harnesses.secrets.lock().unwrap().get(&foo, "BAR"),
      Some("baz"),
    );
  }
}
