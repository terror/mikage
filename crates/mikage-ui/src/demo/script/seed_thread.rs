use super::*;

pub(super) struct SeedThread {
  pub(super) beats: Vec<(u64, Beat)>,
  pub(super) created: i64,
  pub(super) ended: i64,
  pub(super) harness: &'static str,
  pub(super) project: ProjectId,
  pub(super) prompt: &'static str,
  pub(super) standing: Standing,
  pub(super) started: i64,
  pub(super) title: &'static str,
  pub(super) upstream: Option<Upstream>,
}

impl SeedThread {
  pub(super) fn play(
    self,
    stage: &mut Stage,
    now: i64,
  ) -> (ThreadId, SessionId) {
    let created = now - self.created;

    let ended = now - self.ended;

    let (thread, session) =
      thread(stage, self.project, self.title, self.harness, created);

    if self.upstream.is_some() {
      stage.emit(
        Event::UpstreamChanged {
          thread,
          upstream: self.upstream,
        },
        created,
      );
    }

    let run = start(stage, session, self.prompt, now - self.started);

    for (_, beat) in self.beats {
      match beat {
        Beat::Change(diffs) => stage.change(run, diffs, ended),
        Beat::Summary(summary) => stage.summarize(run, summary),
        Beat::Update(event) => {
          stage.streams.entry(run).or_default().push(event);
        }
        Beat::Ask(_)
        | Beat::Complete
        | Beat::Schedule { .. }
        | Beat::Suggest(_)
        | Beat::Title(_) => {}
      }
    }

    let transcript = stage.streams.remove(&run).unwrap_or_default();

    stage.diff(run, ended);

    stage.emit(
      Event::RunCompleted {
        id: run,
        stop_reason: StopReason::EndTurn,
        transcript,
      },
      ended,
    );

    stage.summarized(run, ended);

    let events = match self.standing {
      Standing::Settled => vec![
        Event::ThreadViewed { run, thread },
        Event::SessionEnded { id: session },
        Event::ThreadClosed { id: thread },
      ],
      Standing::Unread => Vec::new(),
      Standing::Viewed => vec![Event::ThreadViewed { run, thread }],
    };

    for event in events {
      stage.emit(event, now);
    }

    (thread, session)
  }
}
