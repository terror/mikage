use super::*;

pub(crate) struct Manifest(pub(crate) Vec<u8>);

impl Manifest {
  #[cfg(test)]
  pub(crate) const ARCHIVE: &str =
    "https://github.com/terror/mikage/releases/download/foo";

  const ARTIFACT: &str = "desktop";

  pub(crate) const FEED: &str =
    "https://github.com/terror/mikage/releases/latest/download/latest.json";

  #[cfg(test)]
  pub(crate) const PAYLOAD: &str = "foo";

  pub(crate) fn feed(config: &UpdaterConfig, url: &str) -> Arc<StaticJsonFeed> {
    Arc::new(StaticJsonFeed::new(url).with_expected_identity(
      config.app_slug.clone(),
      Self::ARTIFACT,
      config.feed_channel.clone(),
    ))
  }

  #[cfg(test)]
  pub(crate) fn signed(
    seed: Option<&[u8; 32]>,
    sequence: u64,
    version: &str,
  ) -> Self {
    const SHA: &str =
      "2c26b46b68ffc68ff99b453c1d30413413422d706483bfa0f98a5e886266e7ae";

    let targets = ["darwin-aarch64", "darwin-x86_64"]
      .into_iter()
      .map(|target| {
        let signature = seed.map(|seed| {
          rune_update::trust::sign_target(
            seed,
            rune_update::trust::TargetSigningMeta {
              app: State::NAME,
              artifact: Self::ARTIFACT,
              channel: "stable",
              checksum: rune_update::model::Checksum::from_hex_sha256(SHA)
                .unwrap(),
              sequence,
              size: 3,
              target_key: target,
              version,
            },
          )
          .unwrap()
        });

        (
          target.to_owned(),
          json!({
            "sha256": SHA,
            "signature": signature,
            "size": 3,
            "url": Self::ARCHIVE,
          }),
        )
      })
      .collect::<serde_json::Map<String, Value>>();

    Self(
      serde_json::to_vec(&json!({
        "app": State::NAME,
        "artifact": Self::ARTIFACT,
        "channel": "stable",
        "release": {
          "rollout_percent": 100,
          "targets": targets,
          "version": version,
        },
        "schema": 1,
        "sequence": sequence,
      }))
      .unwrap(),
    )
  }

  pub(crate) fn verify(self, key: PublicKey) -> Result {
    let config = UpdaterConfig::new(State::NAME, "0.0.0")
      .with_trust(PublicKey::policy(&[key]));

    let transport = Arc::new(self);

    for arch in [TargetArch::Aarch64, TargetArch::X86_64] {
      let platform = TargetPlatform {
        arch,
        install: InstallKind::MacosApp,
        os: TargetOs::Macos,
      };

      let context = |message: String| error::Manifest {
        message,
        target: platform.target_key(),
      };

      let outcome = UpdateEngine::new(
        config.clone(),
        Self::feed(&config, Self::FEED),
        transport.clone(),
        Arc::new(MemoryUpdateStore::default()),
      )
      .check_feed_required(platform, &[])
      .map_err(|error| context(error.to_string()).build())?;

      ensure!(
        matches!(outcome, FeedOutcome::Available(_)),
        context("it offers no release".into()),
      );
    }

    Ok(())
  }
}

impl transport::Transport for Manifest {
  fn get(
    &self,
    _: &HttpRequest,
  ) -> std::result::Result<HttpResponse, TransportError> {
    Ok(HttpResponse {
      body: Box::new(io::Cursor::new(self.0.clone())),
      headers: Vec::new(),
      status: 200,
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn verify() {
    #[track_caller]
    fn case(seed: Option<&[u8; 32]>, expected: std::result::Result<(), &str>) {
      assert_eq!(
        Manifest::signed(seed, 1, "1.3.0")
          .verify(PublicKey(rune_update::trust::public_key_from_secret(
            &[1; 32],
          )))
          .map_err(|error| error.to_string()),
        expected.map_err(Into::into),
      );
    }

    case(Some(&[1; 32]), Ok(()));

    case(
      Some(&[2; 32]),
      Err(
        "update manifest is not valid for `darwin-aarch64`: Ed25519 \
         signature verification failed against all trusted public keys",
      ),
    );

    case(
      None,
      Err(
        "update manifest is not valid for `darwin-aarch64`: manifest is \
         missing required Ed25519 signature",
      ),
    );
  }
}
