use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Receipt {
  pub(crate) answer: Option<String>,
  pub(crate) index: usize,
  pub(crate) key: String,
  pub(crate) label: String,
  pub(crate) prompt: String,
}

impl Receipt {
  pub(crate) fn all(s: &State, run: RunId) -> Vec<Self> {
    let mut receipts = s
      .model
      .approvals()
      .iter()
      .filter(|(_, approval)| approval.run == Some(run))
      .filter_map(|(id, approval)| Self::new(s, *id, approval))
      .collect::<Vec<Self>>();

    receipts.sort_by_key(|receipt| receipt.index);

    receipts
  }

  fn new(s: &State, id: ApprovalId, approval: &Approval) -> Option<Self> {
    let subject = approval::subject(s, approval);

    let request = match &subject {
      Some(command) if approval.detail.kind == ToolKind::Execute => {
        command.clone()
      }
      _ => approval.title.clone(),
    };

    let settled = |verdict: &str| (format!("{verdict} · {request}"), None);

    let answered = |answer: &str| (request.clone(), Some(answer.to_owned()));

    let (label, answer) = match &approval.state {
      ApprovalState::Expired { .. } => settled("Expired"),
      ApprovalState::Pending => return None,
      ApprovalState::Resolved { response } => match response {
        ApprovalResponse::Answered { text } => answered(text),
        ApprovalResponse::Declined => settled("Declined"),
        ApprovalResponse::Selected { option } => {
          let option = approval
            .options
            .iter()
            .find(|candidate| candidate.id == *option)?;

          match option.kind {
            ApprovalOptionKind::AllowAlways => settled("Always allowed"),
            ApprovalOptionKind::AllowOnce => settled("Allowed once"),
            ApprovalOptionKind::Other => answered(&option.name),
            ApprovalOptionKind::RejectAlways => settled("Always declined"),
            ApprovalOptionKind::RejectOnce => settled("Declined"),
          }
        }
      },
    };

    let mut lines = vec![request.clone()];

    if State::asks(approval) {
      lines.extend(
        approval
          .options
          .iter()
          .map(|option| format!("• {}", option.name)),
      );

      if let ApprovalState::Resolved {
        response: ApprovalResponse::Answered { text },
      } = &approval.state
      {
        lines.push(text.clone());
      }
    } else {
      lines.extend(
        subject
          .iter()
          .flat_map(|subject| subject.lines())
          .filter(|line| !request.contains(line))
          .map(str::to_owned),
      );
    }

    Some(Self {
      answer,
      index: approval.index,
      key: format!("approval-{id}/asked"),
      label,
      prompt: lines.join("\n"),
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new() {
    #[track_caller]
    fn case(
      kind: ToolKind,
      options: &[ApprovalOptionKind],
      state: ApprovalState,
      expected: Option<(&str, Option<&str>, &str)>,
    ) {
      let approval = Approval {
        detail: ToolDetail {
          input: Some(r#"{"command":"bar"}"#.into()),
          kind,
          locations: vec!["/foo".into(), "/baz".into()],
          ..ToolDetail::default()
        },
        index: 0,
        input: options.is_empty(),
        options: options
          .iter()
          .map(|kind| ApprovalOption {
            id: format!("{kind:?}"),
            kind: *kind,
            name: "qux".into(),
          })
          .collect(),
        run: None,
        session: SessionId::generate(),
        state,
        title: "Edit /foo".into(),
      };

      assert_eq!(
        Receipt::new(&State::new(), ApprovalId::generate(), &approval)
          .as_ref()
          .map(|receipt| (
            receipt.label.as_str(),
            receipt.answer.as_deref(),
            receipt.prompt.as_str(),
          )),
        expected,
      );
    }

    use {
      ApprovalOptionKind::{
        AllowAlways, AllowOnce, Other, RejectAlways, RejectOnce,
      },
      ToolKind::{Edit, Execute},
    };

    let all = [AllowAlways, AllowOnce, RejectAlways, RejectOnce];

    let resolved = |response| ApprovalState::Resolved { response };

    let selected = |kind: ApprovalOptionKind| {
      resolved(ApprovalResponse::Selected {
        option: format!("{kind:?}"),
      })
    };

    case(Execute, &all, ApprovalState::Pending, None);
    case(
      Execute,
      &all,
      selected(AllowOnce),
      Some(("Allowed once · bar", None, "bar")),
    );
    case(
      Edit,
      &all,
      selected(AllowAlways),
      Some(("Always allowed · Edit /foo", None, "Edit /foo\n/baz")),
    );
    case(
      Execute,
      &all,
      selected(RejectOnce),
      Some(("Declined · bar", None, "bar")),
    );
    case(
      Execute,
      &all,
      selected(RejectAlways),
      Some(("Always declined · bar", None, "bar")),
    );
    case(
      Execute,
      &all,
      resolved(ApprovalResponse::Declined),
      Some(("Declined · bar", None, "bar")),
    );
    case(
      Execute,
      &all,
      ApprovalState::Expired {
        reason: "foo".into(),
      },
      Some(("Expired · bar", None, "bar")),
    );
    case(
      ToolKind::Other,
      &[Other],
      selected(Other),
      Some(("Edit /foo", Some("qux"), "Edit /foo\n• qux")),
    );
    case(
      ToolKind::Other,
      &[],
      resolved(ApprovalResponse::Answered { text: "bar".into() }),
      Some(("Edit /foo", Some("bar"), "Edit /foo\nbar")),
    );
  }
}
