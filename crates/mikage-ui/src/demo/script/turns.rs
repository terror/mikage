use super::*;

pub(crate) fn declined() -> VecDeque<(u64, Beat)> {
  message(
    "Okay, I left the tests alone. The change is in place, so run \
     them when you're ready.",
  )
  .into_iter()
  .chain([(300, Beat::Complete)])
  .collect()
}

pub(crate) fn setup(request: &str) -> VecDeque<(u64, Beat)> {
  let schedule = Example::ALL
    .into_iter()
    .find(|example| example.text() == request)
    .map_or_else(
      || Schedule::Cron {
        expression: "0 9 * * *".parse().unwrap(),
      },
      Example::schedule,
    );

  let task = request.split_once(", ").map_or(request, |(_, task)| task);

  let mut chars = task.chars();

  let title = chars.next().map_or_default(|first| {
    first.to_uppercase().chain(chars).collect::<String>()
  });

  let words = automations::words(&schedule, 0);

  [
    thought("I'll schedule this with create_automation."),
    tool(
      ToolKind::Other,
      "create_automation",
      Some(&format!("{title}: {words}")),
    ),
    vec![(
      200,
      Beat::Schedule {
        prompt: format!("{title}."),
        schedule,
        title: title.clone(),
      },
    )],
    message(&format!(
      "Done. “{title}” is scheduled: {words}, server time. Each run posts in \
       this thread. Pause, change or delete it from Scheduled."
    )),
  ]
  .concat()
  .into_iter()
  .chain([(300, Beat::Complete)])
  .collect()
}
