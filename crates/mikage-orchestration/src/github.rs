use {
  self::{
    check::Check, status_view::StatusView, view::View, view_state::ViewState,
  },
  super::*,
};

mod check;
mod status_view;
mod view;
mod view_state;

pub(crate) struct GitHub<'a> {
  pub(crate) gh: &'a Gh,
  pub(crate) timeout: Duration,
  pub(crate) worktree: &'a Utf8Path,
}

impl GitHub<'_> {
  pub(crate) async fn check(&self, remote: &str, url: &str) -> Result {
    let host = Self::host(url).context(error::GitHubRemote { remote, url })?;

    let status = self.run(&["auth", "status", "--hostname", host]).await;

    match status {
      Ok(_) => Ok(()),
      Err(Error::CommandStatus { .. }) if host.contains("github") => {
        error::GitHubUnauthenticated.fail()
      }
      Err(Error::CommandStatus { .. }) => {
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
    let output = match self.run(&["pr", "view", "--json", View::FIELDS]).await {
      Ok(output) => output,
      Err(Error::CommandStatus { stderr, .. })
        if stderr.starts_with("no pull requests found") =>
      {
        return Ok(None);
      }
      Err(error) => return Err(error),
    };

    let view = View::parse(&output)?;

    if !view.open() {
      return Ok(None);
    }

    let status = match self.status(&view.url).await {
      Ok(status) => Some(status),
      Err(Error::CommandStatus { .. } | Error::Timeout { .. }) => None,
      Err(error) => return Err(error),
    };

    Ok(Some(view.pull_request(status)))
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
    let output =
      tokio::time::timeout(self.timeout, self.gh.run(self.worktree, args))
        .await
        .ok()
        .context(error::Timeout {
          command: format!("gh {}", args[..2].join(" ")),
          timeout: self.timeout,
        })?;

    if let Err(error) = &output
      && error.kind() == io::ErrorKind::NotFound
    {
      return error::GitHubMissing.fail();
    }

    let command = format!("gh {}", args.join(" "));

    String::from_utf8(command_output(&command, output)?)
      .context(error::CommandUtf8 { command })
  }

  pub(crate) async fn status(&self, url: &str) -> Result<PullRequestStatus> {
    let output = self
      .run(&["pr", "view", url, "--json", StatusView::FIELDS])
      .await?;

    Ok(StatusView::parse(&output)?.status())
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
