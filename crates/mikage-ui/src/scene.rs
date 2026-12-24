use {super::*, turn::Turn};

pub(crate) use self::{
  approvals::*, automations::*, composer::*, git::*, inspector::*, media::*,
  palette::*, seed::*, settings::*, setup::*, sidebar::*, stress::*,
  terminal::*, transcript::*,
};

mod approvals;
mod automations;
mod composer;
mod git;
mod inspector;
mod media;
mod palette;
mod seed;
mod settings;
mod setup;
mod sidebar;
mod stress;
mod terminal;
mod transcript;
mod turn;

macro_rules! scenes {
  ($($scene:ident),* $(,)?) => {
    vec![$((
      stringify!($scene).replace('_', "-").leak(),
      |s| detached(s, $scene),
    )),*]
  };
}

const MINUTE: i64 = 60_000;

pub(crate) static SCENES: LazyLock<Vec<Scene>> = LazyLock::new(|| {
  scenes![
    about,
    about_command,
    about_downloading,
    about_failed,
    about_ready,
    about_refused,
    about_restart,
    about_update,
    add_project,
    approval,
    archive,
    attachments,
    automation_setup,
    automation_thread,
    automations,
    automations_empty,
    automations_picker,
    branches,
    checkout,
    checkout_commit,
    checkout_rewind,
    checkout_shared,
    clone_project,
    clones,
    commit,
    commit_default,
    commit_generating,
    compaction,
    defaults,
    delete_confirm,
    demo,
    diff_error,
    drafts,
    empty,
    failed,
    file,
    file_preview,
    file_tree,
    find,
    fork,
    fork_source,
    fresh,
    git_options,
    hero,
    inbox,
    inspector,
    jobs,
    keybindings,
    launcher,
    limited,
    linked_draft,
    linked_prompt,
    loading,
    machine,
    mcp_server_add,
    mcp_server_edit,
    mcp_server_refused,
    mcp_servers,
    mcp_servers_empty,
    minimap,
    multi_select,
    multiline,
    new_project,
    no_turns,
    palette,
    palette_messages,
    palette_projects,
    palette_themes,
    paused,
    permissions,
    picker,
    picker_setup,
    placement,
    provider_add,
    provider_add_refused,
    provider_edit,
    provider_edit_refused,
    providers,
    pull_request,
    pull_request_draft,
    pull_request_merged,
    push_failed,
    question,
    question_answered,
    question_input,
    queued,
    queued_many,
    reading,
    readme,
    receipts,
    remove_confirm,
    reply_image,
    reply_video,
    retry,
    review,
    rewind,
    settings,
    settled,
    setup,
    setup_cancelled,
    setup_failed,
    sheet,
    shell,
    side_chat,
    side_chat_main,
    sidebar,
    sidebar_flat,
    sidebar_scoped,
    sidebar_settled,
    signed_out,
    slash,
    stress,
    stress_approval,
    suggestion,
    summary,
    tasks,
    terminal,
    terminal_close,
    terminal_find,
    terminal_scrollback,
    terminal_split,
    themes,
    thinking,
    threads,
    tool_diff,
    tools,
    triage,
    turn,
    usage,
    usage_empty,
    usage_limits,
    video,
    video_viewer,
    welcome,
    woken,
    worklog,
    worktrees,
  ]
});

const SECOND: i64 = 1000;

type Scene = (&'static str, fn(&mut State));

struct Demo {
  approval: ThreadId,
  bench: ThreadId,
  failed: ThreadId,
  main: ThreadId,
  project: ProjectId,
  spares: vec::IntoIter<ThreadId>,
}

impl Demo {
  fn spare(&mut self) -> ThreadId {
    self.spares.next().unwrap()
  }
}

pub(crate) fn demo(s: &mut State) {
  opened(s);
}

fn detached(s: &mut State, scene: fn(&mut State)) {
  s.editors = vec![Editor::Zed, Editor::Finder];
  s.mode = Mode::Scene;
  scene(s);
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn deterministic() {
    fn rows(scene: fn(&mut State)) -> Vec<String> {
      let state = State::staged(scene);

      state
        .rows()
        .into_iter()
        .map(|row| match row {
          Row::Project { id, .. } => state.model.projects()[&id].name.clone(),
          Row::Thread(id, _) => state.model.threads()[&id].title.clone(),
        })
        .collect()
    }

    for (name, scene) in SCENES.iter() {
      assert_eq!(rows(*scene), rows(*scene), "{name}");
    }
  }
}
