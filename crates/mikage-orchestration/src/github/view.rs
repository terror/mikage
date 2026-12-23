use super::*;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct View {
  is_draft: bool,
  number: u64,
  review_decision: String,
  state: ViewState,
  status_check_rollup: Option<Vec<Check>>,
  title: String,
  url: String,
}

impl View {
  pub(crate) fn open(&self) -> bool {
    self.state == ViewState::Open
  }

  pub(crate) fn parse(output: &str) -> Result<Self> {
    serde_json::from_str(output).context(error::GitHubJson { output })
  }

  pub(crate) fn pull_request(self) -> PullRequest {
    PullRequest {
      number: self.number,
      status: Some(self.status()),
      title: self.title,
      url: self.url,
    }
  }

  pub(crate) fn status(&self) -> PullRequestStatus {
    let checks = self
      .status_check_rollup
      .iter()
      .flatten()
      .filter_map(Check::state)
      .fold(Checks::default(), |checks, state| match state {
        CheckState::Failing => Checks {
          failing: checks.failing + 1,
          ..checks
        },
        CheckState::Passing => Checks {
          passing: checks.passing + 1,
          ..checks
        },
        CheckState::Pending => Checks {
          pending: checks.pending + 1,
          ..checks
        },
      });

    let review = match self.review_decision.as_str() {
      "APPROVED" => Some(ReviewDecision::Approved),
      "CHANGES_REQUESTED" => Some(ReviewDecision::ChangesRequested),
      "REVIEW_REQUIRED" => Some(ReviewDecision::Required),
      _ => None,
    };

    let state = match self.state {
      ViewState::Closed => PullRequestState::Closed,
      ViewState::Merged => PullRequestState::Merged,
      ViewState::Open if self.is_draft => PullRequestState::Draft,
      ViewState::Open => PullRequestState::Open,
    };

    PullRequestStatus {
      checks,
      review,
      state,
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc};

  #[test]
  fn status() {
    #[track_caller]
    fn case(
      draft: bool,
      review: &str,
      state: &str,
      checks: &str,
      expected: PullRequestStatus,
    ) {
      let output = format!(
        r#"{{
          "isDraft": {draft},
          "number": 1,
          "reviewDecision": "{review}",
          "state": "{state}",
          "statusCheckRollup": {checks},
          "title": "foo",
          "url": "bar"
        }}"#,
      );

      assert_eq!(
        View::parse(&output).unwrap().pull_request(),
        PullRequest {
          number: 1,
          status: Some(expected),
          title: "foo".into(),
          url: "bar".into(),
        },
      );
    }

    let status = |state| PullRequestStatus {
      checks: Checks::default(),
      review: None,
      state,
    };

    case(false, "", "OPEN", "null", status(PullRequestState::Open));

    case(true, "", "OPEN", "[]", status(PullRequestState::Draft));

    case(true, "", "CLOSED", "[]", status(PullRequestState::Closed));

    case(
      false,
      "APPROVED",
      "MERGED",
      "[]",
      PullRequestStatus {
        review: Some(ReviewDecision::Approved),
        ..status(PullRequestState::Merged)
      },
    );

    case(
      false,
      "CHANGES_REQUESTED",
      "OPEN",
      indoc! {r#"
        [
          {"__typename": "CheckRun", "conclusion": "SUCCESS", "status": "COMPLETED"},
          {"__typename": "CheckRun", "conclusion": "SKIPPED", "status": "COMPLETED"},
          {"__typename": "CheckRun", "conclusion": "FAILURE", "status": "COMPLETED"},
          {"__typename": "CheckRun", "conclusion": "CANCELLED", "status": "COMPLETED"},
          {"__typename": "CheckRun", "conclusion": "", "status": "IN_PROGRESS"},
          {"__typename": "CheckRun", "conclusion": "", "status": "QUEUED"},
          {"__typename": "CheckRun", "conclusion": "ACTION_REQUIRED", "status": "COMPLETED"},
          {"__typename": "StatusContext", "state": "SUCCESS"},
          {"__typename": "StatusContext", "state": "PENDING"},
          {"__typename": "StatusContext", "state": "ERROR"}
        ]
      "#},
      PullRequestStatus {
        checks: Checks {
          failing: 3,
          passing: 2,
          pending: 4,
        },
        review: Some(ReviewDecision::ChangesRequested),
        state: PullRequestState::Open,
      },
    );

    case(
      false,
      "REVIEW_REQUIRED",
      "OPEN",
      "[]",
      PullRequestStatus {
        review: Some(ReviewDecision::Required),
        ..status(PullRequestState::Open)
      },
    );
  }
}
