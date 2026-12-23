use super::*;

#[derive(Debug)]
pub struct Checkout(Utf8PathBuf);

impl Checkout {
  const IDENTITY: [&str; 3] = [
    "commit.gpgsign=false",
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
  pub fn git(&self, args: &[&str]) -> String {
    let output = process::Command::new("git")
      .arg("-C")
      .arg(&self.0)
      .args(Self::IDENTITY.iter().flat_map(|config| ["-c", *config]))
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
  pub fn identify(&self) -> &Self {
    for config in Self::IDENTITY {
      let (key, value) = config.split_once('=').unwrap();

      self.git(&["config", key, value]);
    }

    self
  }

  #[track_caller]
  pub fn init(path: &Utf8Path) -> Self {
    std::fs::create_dir_all(path).unwrap();

    let checkout = Self::new(path);

    checkout.git(&["init", "--quiet", "--initial-branch=main"]);

    checkout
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

  #[track_caller]
  pub fn write(&self, path: &str, content: &str) -> &Self {
    let path = self.0.join(path);

    std::fs::create_dir_all(path.parent().unwrap()).unwrap();

    std::fs::write(path, content).unwrap();

    self
  }
}
