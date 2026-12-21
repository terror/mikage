use super::*;

mod approve;
mod archive;
mod cancel;
mod close;
mod commit;
mod config;
mod delete;
mod fork;
mod list;
mod new;
mod pin;
mod pr;
mod rename;
mod reopen;
mod rewind;
mod send;
mod show;
mod snooze;
mod unarchive;
mod unpin;
mod wake;
mod watch;

#[derive(Parser)]
pub(crate) struct Threads {
  #[command(subcommand)]
  action: Action,
  #[command(flatten)]
  server: ServerArguments,
}

#[derive(Parser)]
enum Action {
  #[command(about = "Answer the pending approval in <THREAD> with <OPTION>")]
  Approve(approve::Approve),
  #[command(about = "Archive <THREAD>, hiding it from the sidebar")]
  Archive(archive::Archive),
  #[command(about = "Cancel the running run in <THREAD>")]
  Cancel(cancel::Cancel),
  #[command(about = "End sessions in <THREAD> and close it")]
  Close(close::Close),
  #[command(
    about = "Commit the changes in <THREAD>, with a generated message unless \
             --message is given"
  )]
  Commit(commit::Commit),
  #[command(about = "Show or set the options of <THREAD>")]
  Config(config::Config),
  #[command(about = "Delete <THREAD> and its history")]
  Delete(delete::Delete),
  #[command(
    about = "Fork <THREAD> into a new thread with its conversation up to a \
             response and a worktree at that response's checkpoint, and print \
             the new thread"
  )]
  Fork(fork::Fork),
  #[command(about = "List threads")]
  List(list::List),
  #[command(about = "Create a thread")]
  New(new::New),
  #[command(about = "Pin <THREAD> to the top of the sidebar")]
  Pin(pin::Pin),
  #[command(
    about = "Commit, push and open a GitHub pull request for <THREAD>, and \
             print its URL"
  )]
  Pr(pr::Pr),
  #[command(about = "Rename <THREAD> to <TITLE>")]
  Rename(rename::Rename),
  #[command(about = "Reopen <THREAD> and restore its worktree")]
  Reopen(reopen::Reopen),
  #[command(about = "Rewind <THREAD> to before <RUN> and print <RUN>'s prompt")]
  Rewind(rewind::Rewind),
  #[command(about = "Send a prompt to <THREAD>")]
  Send(send::Send),
  #[command(about = "Show <THREAD> and its runs")]
  Show(show::Show),
  #[command(about = "Snooze <THREAD> until a time, or until woken")]
  Snooze(snooze::Snooze),
  #[command(about = "Unarchive <THREAD>")]
  Unarchive(unarchive::Unarchive),
  #[command(about = "Unpin <THREAD>")]
  Unpin(unpin::Unpin),
  #[command(about = "Wake <THREAD> from a snooze")]
  Wake(wake::Wake),
  #[command(about = "Stream <THREAD> until its runs finish")]
  Watch(watch::Watch),
}

impl Threads {
  pub(crate) async fn run(self, data: &Utf8Path) -> Result {
    let remote = self.server.connect(data).await?;

    match self.action {
      Action::Approve(approve) => approve.run(remote).await,
      Action::Archive(archive) => archive.run(remote).await,
      Action::Cancel(cancel) => cancel.run(remote).await,
      Action::Close(close) => close.run(remote).await,
      Action::Commit(commit) => commit.run(remote).await,
      Action::Config(config) => config.run(remote).await,
      Action::Delete(delete) => delete.run(remote).await,
      Action::Fork(fork) => fork.run(remote).await,
      Action::List(list) => list.run(remote).await,
      Action::New(new) => new.run(remote).await,
      Action::Pin(pin) => pin.run(remote).await,
      Action::Pr(pr) => pr.run(remote).await,
      Action::Rename(rename) => rename.run(remote).await,
      Action::Reopen(reopen) => reopen.run(remote).await,
      Action::Rewind(rewind) => rewind.run(remote).await,
      Action::Send(send) => send.run(remote).await,
      Action::Show(show) => show.run(remote).await,
      Action::Snooze(snooze) => snooze.run(remote).await,
      Action::Unarchive(unarchive) => unarchive.run(remote).await,
      Action::Unpin(unpin) => unpin.run(remote).await,
      Action::Wake(wake) => wake.run(remote).await,
      Action::Watch(watch) => watch.run(remote).await,
    }
  }
}
