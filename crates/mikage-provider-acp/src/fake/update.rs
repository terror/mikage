use super::*;

pub(crate) fn commands() -> SessionUpdate {
  SessionUpdate::AvailableCommandsUpdate(AvailableCommandsUpdate::new(vec![
    AvailableCommand::new("foo", "bar"),
  ]))
}

pub(crate) fn compaction(status: CompactionStatus) -> SessionUpdate {
  SessionUpdate::CompactionUpdate(CompactionUpdate::new("foo", status))
}

pub(crate) fn done(id: &'static str) -> SessionUpdate {
  let fields = ToolCallUpdateFields::new().status(ToolCallStatus::Completed);

  SessionUpdate::ToolCallUpdate(ToolCallUpdate::new(id, fields))
}

pub(crate) fn edit(path: &Utf8Path) -> SessionUpdate {
  SessionUpdate::ToolCall(
    ToolCall::new("foo", "Write foo")
      .kind(ToolKind::Edit)
      .status(ToolCallStatus::InProgress)
      .locations(vec![ToolCallLocation::new(path)])
      .content(vec![Diff::new(path, "bar\n").into()]),
  )
}

pub(crate) fn read(name: &'static str, extra: Option<Extra>) -> SessionUpdate {
  SessionUpdate::ToolCall(
    ToolCall::new(name, format!("Read {name}"))
      .kind(ToolKind::Read)
      .status(ToolCallStatus::Completed)
      .meta(extra.and_then(Extra::into_option)),
  )
}

pub(crate) fn reconnecting(
  message: &str,
  details: Option<&str>,
) -> SessionUpdate {
  let error = json!({
    "additionalDetails": details,
    "message": message,
    "turnId": "foo",
    "willRetry": true,
  });

  let meta = [("codex".to_owned(), json!({"error": error}))]
    .into_iter()
    .collect::<Meta>();

  SessionUpdate::SessionInfoUpdate(SessionInfoUpdate::new().meta(meta))
}

pub(crate) fn say(text: impl Into<String>) -> SessionUpdate {
  SessionUpdate::AgentMessageChunk(ContentChunk::new(text.into().into()))
}

pub(crate) fn used(cost: Option<f64>, extra: Option<Extra>) -> SessionUpdate {
  SessionUpdate::UsageUpdate(
    UsageUpdate::new(53_000, 200_000)
      .cost(cost.map(|cost| Cost::new(cost, "USD")))
      .meta(extra.and_then(Extra::into_option)),
  )
}
