use super::*;

pub struct Tailscale {
  program: PathBuf,
  timeout: Duration,
}

impl Tailscale {
  const TIMEOUT: Duration = Duration::from_secs(5);

  #[must_use]
  pub fn new(program: PathBuf) -> Self {
    Self {
      program,
      timeout: Self::TIMEOUT,
    }
  }

  async fn run<T: DeserializeOwned>(&self, arguments: &[&str]) -> Result<T> {
    let command = format!("tailscale {}", arguments.join(" "));

    let output = timeout(
      self.timeout,
      Command::new(&self.program)
        .args(arguments)
        .kill_on_drop(true)
        .stdin(Stdio::null())
        .output(),
    )
    .await
    .ok()
    .context(error::Timeout { command: &command })?
    .context(error::Spawn { command: &command })?;

    ensure!(
      output.status.success(),
      error::Command {
        command,
        stderr: output.stderr,
      },
    );

    serde_json::from_slice(&output.stdout)
      .context(error::Deserialize { command })
  }

  pub async fn status(&self) -> Result<Status> {
    self.run(&["status", "--json", "--peers=false"]).await
  }

  pub async fn whois(&self, address: SocketAddr) -> Result<Whois> {
    self.run(&["whois", "--json", &address.to_string()]).await
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[tokio::test]
  async fn failures() {
    let fake = TestTailscale::default();

    let tailscale = Tailscale {
      program: fake.program(),
      timeout: Duration::from_millis(100),
    };

    assert_eq!(
      tailscale.status().await.unwrap_err().to_string(),
      "`tailscale status --json --peers=false` failed: peer not found",
    );

    fake.reply("status", "foo");

    assert_eq!(
      tailscale.status().await.unwrap_err().to_string(),
      "failed to parse output of `tailscale status --json --peers=false`",
    );

    fake.hang("whois");

    assert_eq!(
      tailscale
        .whois("192.0.2.1:2".parse().unwrap())
        .await
        .unwrap_err()
        .to_string(),
      "`tailscale whois --json 192.0.2.1:2` timed out",
    );

    assert_eq!(
      Tailscale::new("foo".into())
        .status()
        .await
        .unwrap_err()
        .to_string(),
      "failed to run `tailscale status --json --peers=false`",
    );
  }

  #[tokio::test]
  async fn status() {
    let fake = TestTailscale::default();

    fake.reply(
      "status",
      indoc! {r#"
        {
          "Self": {
            "HostName": "foo",
            "TailscaleIPs": ["100.64.0.1"],
            "UserID": 1
          }
        }
      "#},
    );

    assert_eq!(
      Tailscale::new(fake.program()).status().await.unwrap(),
      Status {
        machine: Machine {
          addresses: Some(vec!["100.64.0.1".parse().unwrap()]),
          user: UserId(1),
        },
      },
    );

    fake.reply("status", r#"{"Self": {"TailscaleIPs": null, "UserID": 1}}"#);

    assert_eq!(
      Tailscale::new(fake.program()).status().await.unwrap(),
      Status {
        machine: Machine {
          addresses: None,
          user: UserId(1),
        },
      },
    );

    assert_eq!(
      fake.calls(),
      ["status --json --peers=false", "status --json --peers=false"],
    );
  }

  #[tokio::test]
  async fn whois() {
    let fake = TestTailscale::default();

    fake.reply(
      "whois",
      indoc! {r#"
        {
          "Node": {
            "Name": "foo",
            "Tags": ["tag:bar"]
          },
          "UserProfile": {
            "ID": 1
          }
        }
      "#},
    );

    let tailscale = Tailscale::new(fake.program());

    assert_eq!(
      tailscale
        .whois("192.0.2.1:2".parse().unwrap())
        .await
        .unwrap(),
      Whois {
        peer: Peer {
          tags: vec!["tag:bar".into()],
        },
        profile: Profile { id: UserId(1) },
      },
    );

    fake.reply("whois", r#"{"Node": {}, "UserProfile": {"ID": 2}}"#);

    assert_eq!(
      tailscale
        .whois("192.0.2.1:2".parse().unwrap())
        .await
        .unwrap(),
      Whois {
        peer: Peer { tags: Vec::new() },
        profile: Profile { id: UserId(2) },
      },
    );

    assert_eq!(
      fake.calls(),
      ["whois --json 192.0.2.1:2", "whois --json 192.0.2.1:2"],
    );
  }
}
