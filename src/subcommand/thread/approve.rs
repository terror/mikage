use super::*;

#[derive(Parser)]
pub(crate) struct Approve {
  #[arg(index = 2, help = "Select <OPTION>")]
  option: String,
  #[arg(index = 1)]
  thread: ThreadId,
}

impl Approve {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.state.thread(self.thread)?;

    let approval = remote
      .approval(self.thread)
      .context(error::ThreadNoApproval { id: self.thread })?;

    remote
      .client
      .run(Command::Resolve {
        approval,
        response: ApprovalResponse::Selected {
          option: self.option,
        },
      })
      .await?;

    Ok(())
  }
}
