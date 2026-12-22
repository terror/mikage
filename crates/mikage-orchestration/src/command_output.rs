use super::*;

pub(crate) fn command_output(
  command: &str,
  output: io::Result<process::Output>,
) -> Result<Vec<u8>> {
  let output = output.context(error::CommandInvoke { command })?;

  ensure! {
    output.status.success(),
    error::CommandStatus {
      command,
      stderr: String::from_utf8(output.stderr)
        .context(error::CommandUtf8 { command })?
        .trim_end(),
    },
  }

  Ok(output.stdout)
}
