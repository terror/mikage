use super::*;

#[derive(Parser)]
pub(crate) struct Arguments {
  version: String,
}

impl Arguments {
  pub(crate) fn run(self) -> Result {
    let changelog = fs::read_to_string(CHANGELOG).context(error::Read)?;

    ensure!(
      !changelog.contains(&format!("## [{}]", self.version)),
      error::Exists {
        version: self.version,
      }
    );

    let tags = command(
      "git",
      &[
        "tag",
        "--list",
        "[0-9]*",
        "--merged",
        "HEAD",
        "--sort=-version:refname",
      ],
    )?;

    let range = match tags.lines().next() {
      Some(tag) => format!("{tag}..HEAD"),
      None => "HEAD".into(),
    };

    let log = command(
      "git",
      &["log", "--reverse", "--format=%H%x1f%ae%x1f%s", &range],
    )?;

    let mut logins = BTreeMap::<String, String>::new();

    let mut entries = Vec::new();

    for line in log.lines() {
      let commit = line.parse::<Commit>()?;

      if let Some((number, title)) = commit.pull_request() {
        let author = command(
          "gh",
          &[
            "pr",
            "view",
            &number.to_string(),
            "--repo",
            REPOSITORY,
            "--json",
            "author",
            "--jq",
            ".author.login",
          ],
        )?;

        entries.push(Entry::new(author, Link::PullRequest(number), title));

        continue;
      }

      if !logins.contains_key(&commit.email) {
        let login = command(
          "gh",
          &[
            "api",
            &format!("repos/{REPOSITORY}/commits/{}", commit.sha),
            "--jq",
            r#".author.login // error("commit has no GitHub author")"#,
          ],
        )?;

        logins.insert(commit.email.clone(), login);
      }

      entries.push(Entry::new(
        logins[&commit.email].clone(),
        Link::Commit(commit.sha),
        &commit.subject,
      ));
    }

    let section = Section::new(
      command("date", &["+%F"])?,
      entries.into_iter().rev(),
      self.version,
    );

    let changelog = match changelog.find("\n## ") {
      Some(index) => format!(
        "{}\n{section}\n{}",
        &changelog[..index],
        &changelog[index + 1..],
      ),
      None => format!("{}\n\n{section}", changelog.trim_end()),
    };

    fs::write(CHANGELOG, changelog).context(error::Write)
  }
}
