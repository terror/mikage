use super::*;

pub(crate) struct Upgrade {
  asked: Option<Version>,
  blocked: Box<dyn Fn() -> Option<String>>,
  cancelled: bool,
  engine: Arc<UpdateEngine>,
  refused: Option<Updates>,
  service: UpdaterService,
  ticket: Option<Ticket>,
}

impl Upgrade {
  const BUNDLE: &str = "io.github.terror.mikage";

  #[cfg(target_os = "macos")]
  const FEED: &str = "MIKAGE_UPDATE_FEED";

  #[cfg(target_os = "macos")]
  const KEY: &str = "MIKAGE_UPDATE_PUBLIC_KEY";

  #[cfg(target_os = "macos")]
  const RESTART: &str = "MIKAGE_UPDATE_RESTART";

  #[cfg(target_os = "macos")]
  const SCRATCH: [&str; 3] = ["MIKAGE_CONFIG", "MIKAGE_DATA", "RUNE_DIRS_ROOT"];

  pub(crate) fn config(keys: &[PublicKey], version: Version) -> UpdaterConfig {
    UpdaterConfig {
      auto_check: false,
      auto_install_on_ready: false,
      bundle_id: Self::BUNDLE.into(),
      excluded_sibling_binaries: vec!["mikage".into()],
      gui_exe_names: vec!["mikage-desktop".into()],
      install_on_quit: false,
      trust: PublicKey::policy(keys),
      user_agent: Some(Github::AGENT.into()),
      ..UpdaterConfig::new(State::NAME, version.to_string())
    }
  }

  pub(crate) fn engine(
    config: &UpdaterConfig,
    feed: &str,
    store: Arc<dyn UpdateStore>,
    transport: Arc<dyn transport::Transport>,
  ) -> Arc<UpdateEngine> {
    Arc::new(UpdateEngine::new(
      config.clone(),
      Manifest::feed(config, feed),
      transport,
      store,
    ))
  }

  fn failed(error: &str) -> Updates {
    Updates::Refused(format!(
      "The update could not be installed: {}.",
      error
        .lines()
        .next()
        .unwrap_or_default()
        .trim_end_matches('.'),
    ))
  }

  pub(crate) fn new(
    blocked: Box<dyn Fn() -> Option<String>>,
    config: &UpdaterConfig,
    engine: Arc<UpdateEngine>,
    platform: MakePlatform,
    store: Arc<dyn UpdateStore>,
    waker: Waker,
  ) -> Self {
    Self {
      asked: None,
      blocked,
      cancelled: false,
      engine,
      refused: None,
      service: UpdaterService::start(
        config,
        platform,
        Some(store),
        None,
        None,
        Some(waker),
      ),
      ticket: None,
    }
  }

  #[cfg(target_os = "macos")]
  fn source() -> Option<(String, Vec<PublicKey>)> {
    if cfg!(debug_assertions) {
      Some((
        env::var(Self::FEED).ok()?,
        vec![env::var(Self::KEY).ok()?.parse().ok()?],
      ))
    } else {
      Some((Manifest::FEED.into(), PublicKey::TRUSTED.into()))
    }
  }

  #[cfg(target_os = "macos")]
  pub(crate) fn start(version: Version, waker: Waker) -> Option<Self> {
    let (feed, keys) = Self::source()?;

    let decision = policy::decide(StartInputs {
      harness_writes: false,
      headless: rune::is_headless(),
      opt_in: cfg!(debug_assertions),
      rooted: Self::SCRATCH.iter().any(|key| env::var_os(key).is_some()),
    });

    if !decision.allowed() {
      return None;
    }

    let exe = env::current_exe().ok()?.canonicalize().ok()?;

    let bundle = bundle_root_from_exe(&exe)?;

    let config = UpdaterConfig {
      auto_check: cfg!(debug_assertions),
      ..Self::config(&keys, version)
    };

    let store = Arc::new(FileUpdateStore::new(
      default_updates_dir(Self::BUNDLE).join("updater-store.json"),
    ));

    let engine = Self::engine(
      &config,
      &feed,
      store.clone(),
      Arc::new(UreqTransport::new()),
    );

    let platform = {
      let config = config.clone();
      let engine = engine.clone();

      move || {
        MacPlatform::with_engine(
          &exe,
          config,
          MacUpdateConfig {
            auto_install_env: cfg!(debug_assertions)
              .then(|| Self::RESTART.into()),
            ..MacUpdateConfig::default()
          },
          engine,
          Arc::new(DefaultHooks),
        )
        .map(|platform| Arc::new(platform) as Arc<dyn Platform>)
      }
    };

    let name = config.app_name.clone();

    Some(Self::new(
      Box::new(move || check_replaceable(&bundle, &name).err()),
      &config,
      engine,
      Box::new(platform),
      store,
      waker,
    ))
  }
}

impl Updater for Upgrade {
  fn cancel(&mut self) {
    self.asked = None;
    self.cancelled = true;
    self.refused = None;
  }

  fn download(&mut self, version: Version) {
    self.refused = (self.blocked)().map(Updates::Refused);

    if self.refused.is_some() {
      return;
    }

    self.asked = Some(version);

    if !self.cancelled {
      self.ticket = Some(self.service.check());
    }
  }

  fn leaving(&mut self) -> bool {
    self.service.take_handoff_quit()
  }

  fn poll(&mut self) -> Option<Updates> {
    self.service.poll();

    if let Some(attempt) = self.service.pending_quit_consent() {
      self.service.approve_quit(attempt);
    }

    if let Some(ticket) = self.ticket
      && let Some(answer) = self.service.take_answer(ticket)
    {
      self.ticket = None;

      if let Answer::Installed(Err(error)) = answer {
        self.refused = Some(Self::failed(&error));
      }
    }

    if let Some(error) = self.service.take_apply_error() {
      self.refused = Some(Self::failed(&error));
    }

    if self.cancelled {
      if let View::Checking | View::Downloading(_) | View::Starting =
        self.service.snapshot().state
      {
        self.engine.cancel_in_flight();

        return self.asked.map(|version| Updates::Downloading {
          percent: None,
          version,
        });
      }

      self.cancelled = false;

      if self.asked.is_some() {
        self.ticket = Some(self.service.check());
      }
    }

    if self.refused.is_some() {
      return self.refused.clone();
    }

    let snapshot = self.service.snapshot();

    let refused = |reason: String| self.asked.map(|_| Updates::Refused(reason));

    let version = |version: &str| version.parse::<Version>().ok();

    match &snapshot.state {
      View::Checking | View::Starting => Some(Updates::Downloading {
        percent: None,
        version: self.asked?,
      }),
      View::Disabled => refused("Updates are turned off on this Mac.".into()),
      View::DownloadRequired(_) => {
        refused("This copy of mikage cannot be replaced in place.".into())
      }
      View::Downloading(next) => Some(Updates::Downloading {
        percent: snapshot
          .progress
          .filter(|progress| progress.step.downloads() && progress.total > 0)
          .and_then(|progress| {
            u8::try_from(
              progress.downloaded.min(progress.total) * 100 / progress.total,
            )
            .ok()
          }),
        version: version(next)?,
      }),
      View::Error(error) => self.asked.map(|_| Self::failed(error)),
      View::Idle => None,
      View::Installed(version) => refused(format!(
        "{version} is already installed. Quit and reopen mikage to use it.",
      )),
      View::Installing(next) => Some(Updates::Restarting(version(next)?)),
      View::Ready(next) => Some(Updates::Ready(version(next)?)),
      View::UpToDate => self.asked.map(|asked| {
        Updates::Refused(format!("The update feed does not offer {asked} yet."))
      }),
    }
  }

  fn quit(&mut self) {
    self.service.quitting();
    self.service.finish_quit();
  }

  fn restart(&mut self) {
    self.ticket = Some(self.service.install());
  }
}
