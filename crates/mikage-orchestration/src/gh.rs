use super::*;

type Run = dyn Fn(&Utf8Path, &[&str]) -> BoxFuture<'static, io::Result<process::Output>>
  + Send
  + Sync;

#[derive(Clone)]
pub(crate) struct Gh(Arc<Run>);

impl Gh {
  pub(crate) fn new(
    run: impl Fn(
      &Utf8Path,
      &[&str],
    ) -> BoxFuture<'static, io::Result<process::Output>>
    + Send
    + Sync
    + 'static,
  ) -> Self {
    Self(Arc::new(run))
  }

  pub(crate) fn program(program: &'static str) -> Self {
    Self::new(move |worktree, args| {
      let mut command = tokio::process::Command::new(program);

      command
        .args(args)
        .current_dir(worktree)
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .env("NO_COLOR", "1");

      Box::pin(async move { command.output_shared().await })
    })
  }

  pub(crate) fn run(
    &self,
    worktree: &Utf8Path,
    args: &[&str],
  ) -> BoxFuture<'static, io::Result<process::Output>> {
    (self.0)(worktree, args)
  }
}
