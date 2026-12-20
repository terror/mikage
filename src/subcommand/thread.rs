use super::*;

mod approve;
mod cancel;
mod close;
mod config;
mod list;
mod new;
mod send;
mod show;
mod watch;

#[derive(Parser)]
pub(crate) struct Threads {
  #[command(subcommand)]
  action: Action,
  #[arg(
    long,
    default_value = ADDRESS,
    global = true,
    help = "Connect to server at <SERVER>"
  )]
  server: SocketAddr,
}

#[derive(Parser)]
enum Action {
  #[command(about = "Answer the pending approval in <THREAD> with <OPTION>")]
  Approve(approve::Approve),
  #[command(about = "Cancel the running run in <THREAD>")]
  Cancel(cancel::Cancel),
  #[command(about = "End sessions in <THREAD> and close it")]
  Close(close::Close),
  #[command(about = "Show or set the options of <THREAD>")]
  Config(config::Config),
  #[command(about = "List threads")]
  List(list::List),
  #[command(about = "Create a thread")]
  New(new::New),
  #[command(about = "Send a prompt to <THREAD>")]
  Send(send::Send),
  #[command(about = "Show <THREAD> and its runs")]
  Show(show::Show),
  #[command(about = "Stream <THREAD> until its runs finish")]
  Watch(watch::Watch),
}

impl Threads {
  pub(crate) async fn run(self, data: &Utf8Path) -> Result {
    let remote = Remote::connect(self.server, data).await?;

    match self.action {
      Action::Approve(approve) => approve.run(remote).await,
      Action::Cancel(cancel) => cancel.run(remote).await,
      Action::Close(close) => close.run(remote).await,
      Action::Config(config) => config.run(remote).await,
      Action::List(list) => {
        list.run(&remote);
        Ok(())
      }
      Action::New(new) => new.run(remote).await,
      Action::Send(send) => send.run(remote).await,
      Action::Show(show) => show.run(&remote),
      Action::Watch(watch) => watch.run(remote).await,
    }
  }
}

fn json(value: &impl Serialize) {
  println!("{}", serde_json::to_string(value).unwrap());
}
