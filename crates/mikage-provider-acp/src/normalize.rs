use super::*;

pub trait Normalize<T> {
  fn normalize(self) -> T;
}

impl Normalize<Option<AgentEvent>> for v1::SessionUpdate {
  fn normalize(self) -> Option<AgentEvent> {
    match self {
      Self::AgentMessageChunk(v1::ContentChunk {
        content: v1::ContentBlock::Text(content),
        ..
      }) => Some(AgentEvent::MessageChunk { text: content.text }),
      Self::AgentThoughtChunk(v1::ContentChunk {
        content: v1::ContentBlock::Text(content),
        ..
      }) => Some(AgentEvent::ThoughtChunk { text: content.text }),
      Self::ToolCall(tool_call) => Some(AgentEvent::ToolCall {
        id: tool_call.tool_call_id.0.to_string(),
        status: tool_call.status.normalize(),
        title: tool_call.title,
      }),
      Self::ToolCallUpdate(update) => Some(AgentEvent::ToolCallUpdate {
        id: update.tool_call_id.0.to_string(),
        status: update.fields.status.map(Normalize::normalize),
        title: update.fields.title,
      }),
      _ => None,
    }
  }
}

impl Normalize<ApprovalOption> for v1::PermissionOption {
  fn normalize(self) -> ApprovalOption {
    ApprovalOption {
      id: self.option_id.0.to_string(),
      kind: self.kind.normalize(),
      name: self.name,
    }
  }
}

impl Normalize<ApprovalOptionKind> for v1::PermissionOptionKind {
  fn normalize(self) -> ApprovalOptionKind {
    match self {
      Self::AllowAlways => ApprovalOptionKind::AllowAlways,
      Self::AllowOnce => ApprovalOptionKind::AllowOnce,
      Self::RejectAlways => ApprovalOptionKind::RejectAlways,
      Self::RejectOnce => ApprovalOptionKind::RejectOnce,
      _ => ApprovalOptionKind::Other,
    }
  }
}

impl Normalize<StopReason> for v1::StopReason {
  fn normalize(self) -> StopReason {
    match self {
      Self::Cancelled => StopReason::Cancelled,
      Self::EndTurn => StopReason::EndTurn,
      Self::MaxTokens => StopReason::MaxTokens,
      Self::MaxTurnRequests => StopReason::MaxTurnRequests,
      Self::Refusal => StopReason::Refusal,
      _ => StopReason::Other,
    }
  }
}

impl Normalize<ToolCallStatus> for v1::ToolCallStatus {
  fn normalize(self) -> ToolCallStatus {
    match self {
      Self::Completed => ToolCallStatus::Completed,
      Self::Failed => ToolCallStatus::Failed,
      Self::InProgress => ToolCallStatus::InProgress,
      _ => ToolCallStatus::Pending,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn session_update() {
    #[track_caller]
    fn case(update: &str, expected: Option<&AgentEvent>) {
      assert_eq!(
        serde_json::from_str::<v1::SessionUpdate>(update)
          .unwrap()
          .normalize()
          .as_ref(),
        expected,
      );
    }

    case(
      r#"{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"foo"}}"#,
      Some(&AgentEvent::MessageChunk { text: "foo".into() }),
    );

    case(
      r#"{"sessionUpdate":"agent_thought_chunk","content":{"type":"text","text":"foo"}}"#,
      Some(&AgentEvent::ThoughtChunk { text: "foo".into() }),
    );

    case(
      r#"{"sessionUpdate":"tool_call","toolCallId":"foo","title":"bar"}"#,
      Some(&AgentEvent::ToolCall {
        id: "foo".into(),
        status: ToolCallStatus::Pending,
        title: "bar".into(),
      }),
    );

    case(
      r#"{"sessionUpdate":"tool_call_update","toolCallId":"foo","status":"completed"}"#,
      Some(&AgentEvent::ToolCallUpdate {
        id: "foo".into(),
        status: Some(ToolCallStatus::Completed),
        title: None,
      }),
    );

    case(
      r#"{"sessionUpdate":"user_message_chunk","content":{"type":"text","text":"foo"}}"#,
      None,
    );
  }
}
