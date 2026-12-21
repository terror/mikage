use super::*;

pub(crate) struct GitHub<'a> {
  pub(crate) program: &'a Utf8Path,
  pub(crate) timeout: Duration,
  pub(crate) worktree: &'a Utf8Path,
}

impl GitHub<'_> {
  const FIELDS: &str = "number,state,title,url";

  pub(crate) async fn check(&self, remote: &str, url: &str) -> Result {
    let host = Self::host(url).context(error::GitHubRemote { remote, url })?;

    let status = self.run(&["auth", "status", "--hostname", host]).await;

    match status {
      Ok(_) => Ok(()),
      Err(Error::GitHubStatus { .. }) if host.contains("github") => {
        error::GitHubUnauthenticated.fail()
      }
      Err(Error::GitHubStatus { .. }) => {
        error::GitHubRemote { remote, url }.fail()
      }
      Err(error) => Err(error),
    }
  }

  pub(crate) async fn create(
    &self,
    content: Option<(String, String)>,
  ) -> Result<PullRequest> {
    match &content {
      Some((title, body)) => {
        self
          .run(&["pr", "create", "--title", title, "--body", body])
          .await?
      }
      None => self.run(&["pr", "create", "--fill"]).await?,
    };

    self.existing().await?.context(error::PullRequestMissing {
      worktree: self.worktree,
    })
  }

  pub(crate) async fn default_branch(&self) -> Result<String> {
    Ok(
      self
        .run(&[
          "repo",
          "view",
          "--json",
          "defaultBranchRef",
          "--jq",
          ".defaultBranchRef.name",
        ])
        .await?
        .trim()
        .to_owned(),
    )
  }

  pub(crate) async fn existing(&self) -> Result<Option<PullRequest>> {
    #[derive(Deserialize)]
    struct View {
      number: u64,
      state: String,
      title: String,
      url: String,
    }

    let output = match self.run(&["pr", "view", "--json", Self::FIELDS]).await {
      Ok(output) => output,
      Err(Error::GitHubStatus { stderr, .. })
        if stderr.starts_with("no pull requests found") =>
      {
        return Ok(None);
      }
      Err(error) => return Err(error),
    };

    let view = serde_json::from_str::<View>(&output)
      .context(error::GitHubJson { output: &output })?;

    Ok((view.state == "OPEN").then_some(PullRequest {
      number: view.number,
      title: view.title,
      url: view.url,
    }))
  }

  fn host(url: &str) -> Option<&str> {
    let authority = match url.split_once("://") {
      Some((_, rest)) => rest.split('/').next()?,
      None => url.split_once(':')?.0,
    };

    let host = authority
      .rsplit_once('@')
      .map_or(authority, |(_, host)| host)
      .split(':')
      .next()?;

    (!host.is_empty() && !host.contains('/')).then_some(host)
  }

  async fn run(&self, args: &[&str]) -> Result<String> {
    let command = args.join(" ");

    let output = tokio::time::timeout(
      self.timeout,
      tokio::process::Command::new(self.program)
        .args(args)
        .current_dir(self.worktree)
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .env("NO_COLOR", "1")
        .output_shared(),
    )
    .await
    .ok()
    .context(error::Timeout {
      command: format!("gh {}", args[..2].join(" ")),
      timeout: self.timeout,
    })?;

    let output = match output {
      Ok(output) => output,
      Err(error) if error.kind() == io::ErrorKind::NotFound => {
        return error::GitHubMissing.fail();
      }
      Err(source) => {
        return Err(source).context(error::GitHubInvoke { command: &command });
      }
    };

    ensure! {
      output.status.success(),
      error::GitHubStatus {
        command: &command,
        stderr: String::from_utf8(output.stderr)
          .context(error::GitHubUtf8 { command: &command })?
          .trim_end(),
      },
    }

    String::from_utf8(output.stdout)
      .context(error::GitHubUtf8 { command: &command })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn host() {
    #[track_caller]
    fn case(url: &str, expected: Option<&str>) {
      assert_eq!(GitHub::host(url), expected);
    }

    case("https://github.com/foo/bar.git", Some("github.com"));
    case("https://foo@github.com:443/foo/bar", Some("github.com"));
    case("ssh://git@github.com:22/foo/bar.git", Some("github.com"));
    case("git@github.com:foo/bar.git", Some("github.com"));
    case("github.com:foo/bar", Some("github.com"));
    case("/foo/bar", None);
    case("file:///foo/bar", None);
    case("../foo", None);
  }
}
