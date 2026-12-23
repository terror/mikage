use super::*;

mod approve;
mod cancel;
mod commit;
mod config;
mod fork;
mod list;
mod new;
mod pr;
mod resume;
mod rewind;
mod send;
mod show;
mod snooze;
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
  Archive { thread: ThreadId },
  #[command(about = "Cancel the running run in <THREAD>")]
  Cancel(cancel::Cancel),
  #[command(about = "End sessions in <THREAD> and close it")]
  Close { thread: ThreadId },
  #[command(
    about = "Commit the changes in <THREAD>, with a generated message unless \
             --message is given"
  )]
  Commit(commit::Commit),
  #[command(about = "Show or set the options of <THREAD>")]
  Config(config::Config),
  #[command(about = "Delete <THREAD> and its history")]
  Delete { thread: ThreadId },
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
  Pin { thread: ThreadId },
  #[command(
    about = "Commit, push and open a GitHub pull request for <THREAD>, and \
             print its URL"
  )]
  Pr(pr::Pr),
  #[command(about = "Rename <THREAD> to <TITLE>")]
  Rename { thread: ThreadId, title: String },
  #[command(about = "Reopen <THREAD> and restore its worktree")]
  Reopen { thread: ThreadId },
  #[command(
    about = "Continue <THREAD> after a usage limit, now or when it resets"
  )]
  Resume(resume::Resume),
  #[command(about = "Rewind <THREAD> to before <RUN> and print <RUN>'s prompt")]
  Rewind(rewind::Rewind),
  #[command(about = "Send a prompt to <THREAD>")]
  Send(send::Send),
  #[command(about = "Show <THREAD> and its runs")]
  Show(show::Show),
  #[command(about = "Snooze <THREAD> until a time, or until woken")]
  Snooze(snooze::Snooze),
  #[command(about = "Unarchive <THREAD>")]
  Unarchive { thread: ThreadId },
  #[command(about = "Unpin <THREAD>")]
  Unpin { thread: ThreadId },
  #[command(about = "Wake <THREAD> from a snooze")]
  Wake { thread: ThreadId },
  #[command(about = "Stream <THREAD> until its runs finish")]
  Watch(watch::Watch),
}

impl Threads {
  pub(crate) async fn run(self, data: &Utf8Path) -> Result {
    let remote = self.server.connect(data).await?;

    let (thread, command) = match self.action {
      Action::Approve(approve) => return approve.run(remote).await,
      Action::Archive { thread } => (
        thread,
        Command::ArchiveThread {
          archived: true,
          thread,
        },
      ),
      Action::Cancel(cancel) => return cancel.run(remote).await,
      Action::Close { thread } => (thread, Command::CloseThread { thread }),
      Action::Commit(commit) => return commit.run(remote).await,
      Action::Config(config) => return config.run(remote).await,
      Action::Delete { thread } => (thread, Command::DeleteThread { thread }),
      Action::Fork(fork) => return fork.run(remote).await,
      Action::List(list) => return list.run(remote).await,
      Action::New(new) => return new.run(remote).await,
      Action::Pin { thread } => (
        thread,
        Command::PinThread {
          pinned: true,
          thread,
        },
      ),
      Action::Pr(pr) => return pr.run(remote).await,
      Action::Rename { thread, title } => {
        (thread, Command::RenameThread { thread, title })
      }
      Action::Reopen { thread } => (thread, Command::ReopenThread { thread }),
      Action::Resume(resume) => return resume.run(remote).await,
      Action::Rewind(rewind) => return rewind.run(remote).await,
      Action::Send(send) => return send.run(remote).await,
      Action::Show(show) => return show.run(remote).await,
      Action::Snooze(snooze) => return snooze.run(remote).await,
      Action::Unarchive { thread } => (
        thread,
        Command::ArchiveThread {
          archived: false,
          thread,
        },
      ),
      Action::Unpin { thread } => (
        thread,
        Command::PinThread {
          pinned: false,
          thread,
        },
      ),
      Action::Wake { thread } => (
        thread,
        Command::SnoozeThread {
          thread,
          until: None,
        },
      ),
      Action::Watch(watch) => return watch.run(remote).await,
    };

    remote.state.thread(thread)?;

    remote.client.run(command).await?;

    Ok(())
  }
}
