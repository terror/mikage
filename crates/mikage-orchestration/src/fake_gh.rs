use {
  self::{error::Error, view::View},
  super::*,
};

mod error;
mod view;

#[derive(Default, Deserialize, Serialize)]
pub struct FakeGh {
  #[serde(skip)]
  pub(crate) log: Vec<String>,
  #[serde(skip)]
  pub(crate) offline: bool,
  pub(crate) view: Option<View>,
}

impl FakeGh {
  #[cfg(test)]
  pub(crate) fn gh(fake: Arc<Mutex<Self>>) -> Gh {
    Gh::new(move |_, args| {
      let (code, stdout, stderr) = match fake.lock().unwrap().run(args) {
        Ok(stdout) => (0, stdout, String::new()),
        Err(error) => (1, String::new(), error.to_string()),
      };

      Box::pin(async move {
        Ok(process::Output {
          status: std::os::unix::process::ExitStatusExt::from_raw(code << 8),
          stdout: stdout.into(),
          stderr: stderr.into(),
        })
      })
    })
  }

  pub fn run(&mut self, args: &[&str]) -> Result<String, Error> {
    self.log.push(args.join(" "));

    match args {
      ["auth", "status", "--hostname", "github.com"] => Ok(String::new()),
      ["auth", "status", "--hostname", _] => error::Unauthenticated.fail(),
      ["pr", "create", "--title", title, "--body", _] => {
        let view = self.view.insert(View::new(title));
        Ok(format!("{}\n", view.url))
      }
      ["pr", "view", "--json", GitHub::FIELDS] => {
        ensure!(!self.offline, error::Offline);

        let view = self.view.as_ref().context(error::NoPullRequest)?;

        Ok(serde_json::to_string(view).unwrap())
      }
      ["pr", "view", url, "--json", GitHub::FIELDS] => {
        ensure!(!self.offline, error::Offline);

        let view = self
          .view
          .as_ref()
          .filter(|view| view.url == *url)
          .context(error::NoPullRequest)?;

        Ok(serde_json::to_string(view).unwrap())
      }
      [
        "repo",
        "view",
        "--json",
        "defaultBranchRef",
        "--jq",
        ".defaultBranchRef.name",
      ] => Ok("main\n".into()),
      _ => error::UnknownCommand {
        command: args.join(" "),
      }
      .fail(),
    }
  }
}
