use super::*;

#[derive(Debug)]
pub struct Checkout(Utf8PathBuf);

impl Checkout {
  const CONFIG: [&str; 4] = [
    "commit.gpgsign=false",
    "maintenance.auto=false",
    "user.email=foo@bar",
    "user.name=foo",
  ];

  #[track_caller]
  pub fn commit(&self, message: &str) -> &Self {
    self.git(&["add", "--all"]);

    self.git(&["commit", "--quiet", "--allow-empty", "--message", message]);

    self
  }

  #[track_caller]
  pub fn create(path: &Utf8Path) -> Self {
    let repository = Self::repository(path);

    let signature = gix::actor::Signature {
      email: "foo@bar".into(),
      name: "foo".into(),
      time: gix::date::Time::now_local_or_utc(),
    };

    let tree = repository
      .write_object(gix::objs::Tree::empty())
      .unwrap()
      .detach();

    let commit = repository
      .write_object(gix::objs::Commit {
        author: signature.clone(),
        committer: signature,
        encoding: None,
        extra_headers: Vec::new(),
        message: "foo\n".into(),
        parents: std::iter::empty().collect(),
        tree,
      })
      .unwrap()
      .detach();

    repository
      .reference(
        "refs/heads/main",
        commit,
        gix::refs::transaction::PreviousValue::MustNotExist,
        "commit (initial): foo",
      )
      .unwrap();

    gix::index::File::from_state(
      gix::index::State::new(repository.object_hash()),
      repository.index_path(),
    )
    .write_to(
      std::fs::File::create(repository.index_path()).unwrap(),
      gix::index::write::Options::default(),
    )
    .unwrap();

    Self::new(path)
  }

  #[track_caller]
  pub fn git(&self, args: &[&str]) -> String {
    let output = process::Command::new("git")
      .arg("-C")
      .arg(&self.0)
      .args(Self::CONFIG.iter().flat_map(|config| ["-c", *config]))
      .args(args)
      .output()
      .unwrap();

    assert!(output.status.success(), "git {args:?} failed: {output:?}");

    String::from_utf8(output.stdout)
      .unwrap()
      .trim_end()
      .to_owned()
  }

  #[track_caller]
  pub fn init(path: &Utf8Path) -> Self {
    Self::repository(path);

    Self::new(path)
  }

  pub fn new(path: &Utf8Path) -> Self {
    Self(path.into())
  }

  pub fn path(&self) -> &Utf8Path {
    &self.0
  }

  #[track_caller]
  pub fn read(&self, path: &str) -> String {
    std::fs::read_to_string(self.0.join(path)).unwrap()
  }

  #[must_use]
  #[track_caller]
  pub fn remote(&self, name: &str) -> Self {
    let remote = Self::new(&self.0.with_file_name("remote"));

    self.git(&[
      "init",
      "--quiet",
      "--bare",
      "--initial-branch=main",
      remote.0.as_str(),
    ]);

    self.git(&["remote", "add", name, remote.0.as_str()]);

    remote
  }

  #[track_caller]
  fn repository(path: &Utf8Path) -> gix::Repository {
    std::fs::create_dir_all(path).unwrap();

    let repository = gix::ThreadSafeRepository::init_opts(
      path,
      gix::create::Kind::WithWorktree,
      gix::create::Options::default(),
      gix::open::Options::isolated().config_overrides(
        Self::CONFIG.into_iter().chain(["init.defaultBranch=main"]),
      ),
    )
    .unwrap()
    .to_thread_local();

    let mut config = std::fs::OpenOptions::new()
      .append(true)
      .open(path.join(".git/config"))
      .unwrap();

    for entry in Self::CONFIG {
      let (key, value) = entry.split_once('=').unwrap();

      let (section, key) = key.split_once('.').unwrap();

      writeln!(config, "[{section}]\n\t{key} = {value}").unwrap();
    }

    repository
  }

  #[track_caller]
  pub fn write(&self, path: &str, content: &str) -> &Self {
    let path = self.0.join(path);

    std::fs::create_dir_all(path.parent().unwrap()).unwrap();

    std::fs::write(path, content).unwrap();

    self
  }
}
