use super::*;

pub(crate) struct OneShot<'a> {
  pub(crate) command: &'a TextCommand,
  pub(crate) env: &'a BTreeMap<String, String>,
  pub(crate) group: Option<&'a ProcessGroup>,
  pub(crate) model: Option<&'a str>,
  pub(crate) prompt: &'a str,
  pub(crate) root: &'a Utf8Path,
}

impl OneShot<'_> {
  const MODEL: &'static str = "{model}";

  const OUTPUT: &'static str = "{output}";

  pub(crate) async fn run(self) -> Result<String> {
    let program = &self.command.program;

    let path = self.root.join("output");

    let model = self.model.unwrap_or_default();

    let mut command = Command::new(program);

    command
      .args(self.command.args.iter().map(|arg| {
        arg
          .replace(Self::MODEL, model)
          .replace(Self::OUTPUT, path.as_str())
      }))
      .envs(self.env)
      .current_dir(self.root.join(Acp::WORK))
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .stderr(Stdio::piped())
      .kill_on_drop(true);

    if let Some(group) = self.group {
      command.process_group(group.id());
    }

    let mut child = command
      .spawn_exclusive()
      .context(error::Spawn { program })?;

    let mut stdin = child.stdin.take().unwrap();

    let (_, output) = tokio::join!(
      async move { stdin.write_all(self.prompt.as_bytes()).await },
      child.wait_with_output(),
    );

    let output = output.context(error::TextWait { program })?;

    ensure! {
      output.status.success(),
      error::TextExit {
        program,
        status: output.status,
        stderr: String::from_utf8(output.stderr)
          .unwrap_or_default()
          .trim(),
      },
    }

    let reply = if self
      .command
      .args
      .iter()
      .any(|arg| arg.contains(Self::OUTPUT))
    {
      fs::read_to_string(&path).context(error::TextOutput { path })?
    } else {
      String::from_utf8(output.stdout).context(error::TextUtf8 { program })?
    };

    Ok(reply.trim().into())
  }
}
