use super::*;

#[derive(Parser)]
pub(crate) struct List {
  #[arg(long, help = "Print JSON")]
  json: bool,
}

#[derive(Serialize)]
struct Listed<'a> {
  id: ThreadId,
  running: bool,
  #[serde(flatten)]
  thread: &'a Thread,
}

impl List {
  pub(crate) fn run(self, remote: &Remote) {
    let listed = remote
      .state
      .threads()
      .iter()
      .map(|(id, thread)| Listed {
        id: *id,
        running: remote.running(*id).is_some(),
        thread,
      })
      .collect::<Vec<Listed>>();

    if self.json {
      json(&listed);
      return;
    }

    for Listed {
      id,
      running,
      thread,
    } in listed
    {
      let status = match (running, thread.state) {
        (true, _) => "running",
        (false, ThreadState::Open) => "idle",
        (false, ThreadState::Closed) => "closed",
      };

      println!("{id}  {status:7}  {}", thread.title);
    }
  }
}
