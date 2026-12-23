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
  #[serde(skip)]
  pub(crate) restricted: bool,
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

  fn pull_request(
    &self,
    url: Option<&str>,
    fields: &str,
  ) -> Result<String, Error> {
    let fields = fields.split(',').collect::<Vec<&str>>();

    ensure!(!self.offline, error::Offline);

    ensure! {
      !self.restricted || !fields.contains(&"statusCheckRollup"),
      error::Restricted,
    }

    let view = self
      .view
      .as_ref()
      .filter(|view| url.is_none_or(|url| view.url == url))
      .context(error::NoPullRequest)?;

    let Value::Object(mut view) = serde_json::to_value(view).unwrap() else {
      unreachable!();
    };

    view.retain(|field, _| fields.contains(&field.as_str()));

    Ok(Value::Object(view).to_string())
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
      ["pr", "view", "--json", fields] => self.pull_request(None, fields),
      ["pr", "view", url, "--json", fields] => {
        self.pull_request(Some(url), fields)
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
