use super::*;

#[derive(Serialize)]
pub(crate) struct Instructions {
  pub(crate) proxy: bool,
}

impl Template for Instructions {
  const NAME: &'static str = "instructions.txt";
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn render() {
    let direct = Instructions { proxy: false }.render();

    assert_eq!(
      direct,
      "You are running inside mikage, which coordinates several coding agents \
       working on the same project. Use the mikage tools to delegate \
       self-contained work to other agents (delegate_task), check on threads \
       (list_threads, read_thread), message the thread that started you or \
       threads you started (send_message), cancel tasks you started \
       (cancel_task), archive, settle, snooze, wake or delete this thread, \
       threads you started or forks you made (triage_thread), list, add or \
       remove projects (list_projects, add_project, remove_project), fork \
       this thread, a thread you started or a fork you made from one of its \
       responses (fork_thread), commit \
       this thread's changes or open a pull request for them (commit_changes, \
       create_pull_request), schedule prompts to run later or on a repeat \
       (create_automation, list_automations, update_automation), and read or change mikage's settings, including \
       adding, turning on and configuring harnesses (list_settings, \
       configure_settings). When a delegated task finishes, its result arrives \
       in this thread as a new message, so keep working or end your turn \
       instead of polling.",
    );

    assert_eq!(
      Instructions { proxy: true }.render(),
      format!(
        "{direct} Only some mikage tools are listed. Find the others with \
         tool_search and call them with tool_call."
      ),
    );
  }
}
