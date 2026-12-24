use super::*;

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "SCREAMING_SNAKE_CASE")]
#[derive(Default)]
pub(crate) struct Settings {
  pub(crate) auth: Option<Utf8PathBuf>,
  pub(crate) category: Option<SessionConfigOptionCategory>,
  pub(crate) error: Option<v1::Error>,
  pub(crate) ignore: Option<String>,
  pub(crate) initialize: Option<InitializeResponse>,
  pub(crate) modes: Option<SessionModeState>,
  pub(crate) reject: Option<String>,
}

impl Settings {
  pub(crate) fn new(env: Vec<(String, String)>) -> Result<Self> {
    let settings = env
      .into_iter()
      .filter(|(_, value)| !value.is_empty())
      .filter_map(|(key, value)| {
        Some((
          key.strip_prefix("FAKE_AGENT_")?.to_owned(),
          serde_json::from_str(&value).unwrap_or(Value::String(value)),
        ))
      })
      .collect::<Value>();

    Ok(Self::deserialize(settings)?)
  }

  pub(crate) fn sign_in(&self) -> Result {
    let path = self.auth.as_ref().context(error::Missing {
      missing: "FAKE_AGENT_AUTH",
    })?;

    Ok(fs::write(path, "")?)
  }

  pub(crate) fn signed_in(&self) -> bool {
    self.auth.as_deref().is_none_or(Utf8Path::exists)
  }

  pub(crate) fn status(&self) -> AuthStatusResponse {
    if self.signed_in() {
      AuthStatusResponse::new(AuthState::Authenticated).accounts(vec![
        AuthAccount::new("bar"),
        AuthAccount::new("foo").active(true),
      ])
    } else {
      AuthStatusResponse::new(AuthState::Unauthenticated)
    }
  }
}
