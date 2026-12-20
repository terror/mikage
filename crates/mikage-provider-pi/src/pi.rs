use super::*;

#[derive(Default)]
pub struct Pi {
  group: Option<Arc<ProcessGroup>>,
}

impl Pi {
  const EXTENSION: &'static str = include_str!("extension.ts");

  pub(crate) const MODE: &'static str = "mode";

  pub(crate) const MODEL: &'static str = "model";

  const PROBE_TIMEOUT: Duration = Duration::from_mins(1);

  const THINKING: &'static str = "thinking";

  async fn catalog(rpc: &Rpc) -> Result<Option<Vec<ConfigOption>>> {
    let state = rpc.request::<State>("get_state", json!({})).await?;

    if state.model.is_none() {
      return Ok(None);
    }

    Ok(Some(Self::options(rpc, "auto").await?))
  }

  fn configuration(
    state: &State,
    models: &[Model],
    levels: Vec<String>,
    mode: &str,
  ) -> Vec<ConfigOption> {
    let model = state.model.as_ref().map(|model| ConfigOption {
      category: Some("model".into()),
      current: model.value(),
      id: Self::MODEL.into(),
      name: "Model".into(),
      values: models
        .iter()
        .map(|model| ConfigValue {
          name: model.name.clone(),
          value: model.value(),
        })
        .collect(),
    });

    let thinking = ConfigOption {
      category: Some("thought_level".into()),
      current: state.thinking_level.clone(),
      id: Self::THINKING.into(),
      name: "Thinking".into(),
      values: levels
        .into_iter()
        .map(|level| {
          let mut name = level.clone();

          name[..1].make_ascii_uppercase();

          ConfigValue { name, value: level }
        })
        .collect(),
    };

    let mode = ConfigOption {
      category: Some("mode".into()),
      current: mode.into(),
      id: Self::MODE.into(),
      name: "Mode".into(),
      values: [("Auto", "auto"), ("Manual", "manual")]
        .into_iter()
        .map(|(name, value)| ConfigValue {
          name: name.into(),
          value: value.into(),
        })
        .collect(),
    };

    model.into_iter().chain([thinking, mode]).collect()
  }

  #[must_use]
  pub fn new(group: Arc<ProcessGroup>) -> Self {
    Self { group: Some(group) }
  }

  pub(crate) async fn options(
    rpc: &Rpc,
    mode: &str,
  ) -> Result<Vec<ConfigOption>> {
    let state = rpc.request::<State>("get_state", json!({})).await?;

    let models = rpc
      .request::<Models>("get_available_models", json!({}))
      .await?;

    let levels = rpc
      .request::<ThinkingLevels>("get_available_thinking_levels", json!({}))
      .await?;

    Ok(Self::configuration(
      &state,
      &models.models,
      levels.levels,
      mode,
    ))
  }

  async fn ready(&self, harness: Harness) -> Probe {
    let version = tokio::time::timeout(
      Self::PROBE_TIMEOUT,
      Command::new(&harness.program)
        .args(&harness.args)
        .arg("--version")
        .envs(&harness.env)
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output(),
    )
    .await
    .ok()
    .and_then(Result::ok)
    .filter(|output| output.status.success())
    .and_then(|output| String::from_utf8(output.stdout).ok())
    .map(|version| version.trim().to_owned())
    .filter(|version| !version.is_empty());

    let state = tokio::time::timeout(Self::PROBE_TIMEOUT, async {
      let (rpc, _records) = Rpc::spawn(
        &harness,
        &[],
        &BTreeMap::new(),
        &std::env::temp_dir(),
        Stdio::null(),
        self.group.as_deref(),
      )?;

      let options = Self::catalog(&rpc).await;

      rpc.kill().await;

      options
    })
    .await;

    match state {
      Ok(Ok(Some(options))) => Probe {
        auth: Vec::new(),
        message: None,
        options,
        status: ProbeStatus::Ready,
        version,
      },
      Ok(Ok(None)) => Probe {
        auth: vec![AuthMethod {
          description: Some("Run `pi` and sign in with /login".into()),
          id: "login".into(),
          name: "Log in".into(),
        }],
        message: None,
        options: Vec::new(),
        status: ProbeStatus::Unauthenticated,
        version,
      },
      Ok(Err(error)) => Probe {
        auth: Vec::new(),
        message: Some(mikage_provider::chain(&error)),
        options: Vec::new(),
        status: ProbeStatus::Error,
        version: None,
      },
      Err(_) => Probe {
        auth: Vec::new(),
        message: Some(format!(
          "`{}` did not start within {} seconds",
          harness.name,
          Self::PROBE_TIMEOUT.as_secs(),
        )),
        options: Vec::new(),
        status: ProbeStatus::Error,
        version: None,
      },
    }
  }

  async fn start(&self, request: OpenSession) -> Result<Opened> {
    let extension = request.log.with_extension("ts");

    std::fs::write(&extension, Self::EXTENSION).context(
      error::ExtensionWrite {
        path: extension.clone(),
      },
    )?;

    let log = File::create(&request.log).context(error::LogCreate {
      path: request.log.clone(),
    })?;

    let args = ["--extension".into(), extension.to_string()]
      .into_iter()
      .chain(
        request
          .resume
          .iter()
          .flat_map(|resume| ["--session-id".into(), resume.clone()]),
      )
      .collect::<Vec<String>>();

    let env = request
      .mcp
      .iter()
      .flat_map(|mcp| {
        [
          ("MIKAGE_INSTRUCTIONS".into(), mcp.instructions.clone()),
          ("MIKAGE_MCP_TOKEN".into(), mcp.token.clone()),
          ("MIKAGE_MCP_URL".into(), mcp.url.clone()),
        ]
      })
      .collect::<BTreeMap<String, String>>();

    let (rpc, records) = Rpc::spawn(
      &request.harness,
      &args,
      &env,
      request.cwd.as_std_path(),
      log,
      self.group.as_deref(),
    )?;

    let state = rpc.request::<State>("get_state", json!({})).await?;

    ensure!(state.model.is_some(), error::NoModel);

    let mode = "auto".to_owned();

    let options = Self::options(&rpc, &mode).await?;

    let (events, receiver) = mpsc::unbounded_channel();

    let commands = rpc
      .request::<Commands>("get_commands", json!({}))
      .await?
      .commands
      .into_iter()
      .map(|command| SlashCommand {
        description: command.description.unwrap_or_default(),
        hint: None,
        name: command.name,
      })
      .collect();

    events.send(ProviderEvent::Commands { commands }).ok();

    Ok(Opened {
      events: receiver,
      native: state.session_id,
      options,
      resumed: request.resume.is_some() && state.message_count > 0,
      session: Box::new(PiSession::spawn(Arc::new(rpc), records, events, mode)),
    })
  }
}

impl Driver for Pi {
  fn open(
    &self,
    request: OpenSession,
  ) -> BoxFuture<'_, mikage_provider::Result<Opened>> {
    Box::pin(async move {
      let harness = request.harness.name.clone();

      match self.start(request).await {
        Err(Error::NoModel { .. }) => {
          mikage_provider::error::Unauthenticated { harness }.fail()
        }
        result => result
          .boxed()
          .context(mikage_provider::error::Open { harness }),
      }
    })
  }

  fn probe(&self, harness: &Harness) -> BoxFuture<'_, Probe> {
    Box::pin(self.ready(harness.clone()))
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_protocol::Exposure,
    mikage_provider::{DriverKind, Instructions},
    tempfile::TempDir,
  };

  const SCRIPT: &str = r#"
    model=${MODEL-foo}
    session=foo
    messages=0

    while [ $# -gt 0 ]; do
      if [ "$1" = --session-id ]; then
        session=$2
        messages=1
      fi
      shift
    done

    reply() {
      printf '{"type":"response","id":"%s","command":"foo","success":true,"data":%s}\n' "$1" "$2"
    }

    chunk() {
      printf '{"type":"message_update","assistantMessageEvent":{"type":"text_delta","contentIndex":0,"delta":"%s"}}\n' "$1"
    }

    settled() {
      printf '{"type":"agent_settled","aborted":%s}\n' "$1"
    }

    while IFS= read -r line; do
      id=$(printf '%s\n' "$line" | sed -n 's/.*"id":"\([^"]*\)".*/\1/p')
      case "$line" in
        *'"type":"get_state"'*)
          if [ -n "$model" ]; then
            current="{\"id\":\"$model\",\"name\":\"Foo\",\"provider\":\"bar\"}"
          else
            current=null
          fi
          reply "$id" "{\"model\":$current,\"thinkingLevel\":\"off\",\"sessionId\":\"$session\",\"messageCount\":$messages}"
          ;;
        *'"type":"get_available_models"'*)
          reply "$id" '{"models":[{"id":"foo","name":"Foo","provider":"bar"},{"id":"baz","name":"Baz","provider":"bar"}]}'
          ;;
        *'"type":"get_available_thinking_levels"'*) reply "$id" '{"levels":["off"]}' ;;
        *'"type":"get_commands"'*)
          reply "$id" '{"commands":[{"name":"foo","description":"bar","source":"prompt"},{"name":"baz","source":"extension"}]}'
          ;;
        *'"type":"set_model"'*)
          model=$(printf '%s\n' "$line" | sed -n 's/.*"modelId":"\([^"]*\)".*/\1/p')
          reply "$id" '{}'
          ;;
        *'"type":"abort"'*) settled true; reply "$id" null ;;
        *'"type":"extension_ui_response"'*) settled false ;;
        *'"type":"prompt"'*)
          reply "$id" '{"disposition":"started"}'
          case "$line" in
            *'"message":"ask"'*)
              chunk ask
              printf '{"type":"extension_ui_request","id":"bar","method":"confirm","title":"baz"}\n'
              ;;
            *'"message":"wait"'*) chunk wait ;;
            *) chunk bar; settled false ;;
          esac
          ;;
      esac
    done
  "#;

  fn fake(model: &str) -> Harness {
    Harness {
      args: vec!["-c".into(), SCRIPT.into(), "pi".into()],
      driver: DriverKind::Pi,
      env: [("MODEL".into(), model.into())].into(),
      exposure: Exposure::Direct,
      instructions: Instructions::Prompt,
      name: "foo".parse().unwrap(),
      program: "sh".into(),
    }
  }

  fn open(dir: &TempDir, model: &str) -> OpenSession {
    OpenSession {
      cwd: Utf8PathBuf::try_from(dir.path().to_path_buf()).unwrap(),
      harness: fake(model),
      log: Utf8PathBuf::try_from(dir.path().join("log")).unwrap(),
      mcp: None,
      resume: None,
    }
  }

  #[tokio::test]
  async fn commands() {
    let dir = TempDir::new().unwrap();

    let mut opened = Pi::default().open(open(&dir, "foo")).await.unwrap();

    assert_eq!(
      opened.events.recv().await.unwrap(),
      ProviderEvent::Commands {
        commands: vec![
          SlashCommand {
            description: "bar".into(),
            hint: None,
            name: "foo".into(),
          },
          SlashCommand {
            description: String::new(),
            hint: None,
            name: "baz".into(),
          },
        ],
      },
    );
  }

  #[tokio::test]
  async fn conformance() {
    let dir = TempDir::new().unwrap();

    mikage_provider::conformance(&Pi::default(), open(&dir, "foo")).await;
  }

  #[tokio::test]
  async fn open_unauthenticated() {
    let dir = TempDir::new().unwrap();

    assert_eq!(
      Pi::default()
        .open(open(&dir, ""))
        .await
        .err()
        .unwrap()
        .to_string(),
      "`foo` is not signed in",
    );
  }

  #[tokio::test]
  async fn probe() {
    fn option(
      category: &str,
      current: &str,
      id: &str,
      name: &str,
      values: &[(&str, &str)],
    ) -> ConfigOption {
      ConfigOption {
        category: Some(category.into()),
        current: current.into(),
        id: id.into(),
        name: name.into(),
        values: values
          .iter()
          .map(|(name, value)| ConfigValue {
            name: (*name).into(),
            value: (*value).into(),
          })
          .collect(),
      }
    }

    assert_eq!(
      Pi::default().probe(&fake("foo")).await,
      Probe {
        auth: Vec::new(),
        message: None,
        options: vec![
          option(
            "model",
            "bar/foo",
            "model",
            "Model",
            &[("Foo", "bar/foo"), ("Baz", "bar/baz")]
          ),
          option(
            "thought_level",
            "off",
            "thinking",
            "Thinking",
            &[("Off", "off")]
          ),
          option(
            "mode",
            "auto",
            "mode",
            "Mode",
            &[("Auto", "auto"), ("Manual", "manual")]
          ),
        ],
        status: ProbeStatus::Ready,
        version: None,
      },
    );

    assert_eq!(
      Pi::default().probe(&fake("")).await.status,
      ProbeStatus::Unauthenticated
    );
  }
}
