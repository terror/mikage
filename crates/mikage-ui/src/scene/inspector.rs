use super::*;

pub(crate) fn diff_error(s: &mut State) {
  inspector(s);

  let thread = s.thread().unwrap();

  s.diff.options.base = Some("origin/main".into());

  s.diff.show(thread, Scope::Changes, &[]);

  s.diff.error = Some("no common commit between `origin/main` and HEAD".into());
}

pub(crate) fn file(s: &mut State) {
  const PATH: &str = "crates/mikage-ui/src/component/sidebar.rs";

  inspector(s);

  let thread = s.thread().unwrap();

  read(s, thread, PATH);

  let quote = Quote::new(
    &s.file.state.files()[0],
    LineRange::line(0, LineRef::new(diff::Side::New, 8)),
    DiffMode::Split,
    None,
  );

  let review = s.review_mut(thread);

  review.writing = Some(CommentBox {
    text: TextEdit::new("Should a pinned thread sort first?"),
    ..CommentBox::new(quote.unwrap())
  });

  review.save();

  s.settle_review();
}

pub(crate) fn file_preview(s: &mut State) {
  inspector(s);

  let thread = s.thread().unwrap();

  read(s, thread, "README.md");

  s.file.rendered = true;
}

pub(crate) fn file_tree(s: &mut State) {
  demo(s);

  let thread = s.thread().unwrap();

  s.preferences.inspector = Visibility::Shown;

  s.preferences.file_tree = Visibility::Shown;

  s.diff.show(
    thread,
    Scope::Changes,
    &[
      FileDiff {
        additions: 3,
        deletions: 1,
        patch: "diff --git a/crates/mikage-ui/src/component/sidebar.rs b/crates/mikage-ui/src/component/sidebar.rs\n--- a/crates/mikage-ui/src/component/sidebar.rs\n+++ b/crates/mikage-ui/src/component/sidebar.rs\n@@ -40,7 +40,9 @@ pub fn sidebar(s: &State) -> El {\n   col()\n-    .w(WIDTH)\n+    .split(SplitView::new(\"sidebar\"))\n+    .min_w(MIN)\n+    .max_w(MAX)\n     .children(rows)\n".into(),
        path: "crates/mikage-ui/src/component/sidebar.rs".into(),
        truncated: false,
      },
      FileDiff {
        additions: 4,
        deletions: 0,
        patch: "diff --git a/crates/mikage-ui/src/split_view.rs b/crates/mikage-ui/src/split_view.rs\nnew file mode 100644\n--- /dev/null\n+++ b/crates/mikage-ui/src/split_view.rs\n@@ -0,0 +1,4 @@\n+pub struct SplitView {\n+  key: &'static str,\n+  width: f32,\n+}\n".into(),
        path: "crates/mikage-ui/src/split_view.rs".into(),
        truncated: false,
      },
      FileDiff {
        additions: 5,
        deletions: 0,
        patch: "diff --git a/crates/mikage-ui/tests/split_view.rs b/crates/mikage-ui/tests/split_view.rs\nnew file mode 100644\n--- /dev/null\n+++ b/crates/mikage-ui/tests/split_view.rs\n@@ -0,0 +1,5 @@\n+#[test]\n+fn clamps() {\n+  let view = SplitView::new(\"sidebar\");\n+  assert_eq!(view.resize(0.0), MIN);\n+}\n".into(),
        path: "crates/mikage-ui/tests/split_view.rs".into(),
        truncated: false,
      },
      FileDiff {
        additions: 1,
        deletions: 1,
        patch: "diff --git a/etc/flows.md b/etc/flows.md\n--- a/etc/flows.md\n+++ b/etc/flows.md\n@@ -12,3 +12,3 @@\n Behaviour: the sidebar lists projects and threads.\n-Its width is fixed.\n+Dragging its edge resizes it through a SplitView.\n \n".into(),
        path: "etc/flows.md".into(),
        truncated: false,
      },
    ],
  );

  s.diff.toggle(0);
}

pub(crate) fn inspector(s: &mut State) {
  demo(s);

  let thread = s.thread().unwrap();

  s.preferences.inspector = Visibility::Shown;

  s.diff.show(
    thread,
    Scope::Changes,
    &[
      FileDiff {
        additions: 3,
        deletions: 1,
        patch: "diff --git a/src/sidebar.rs b/src/sidebar.rs\n--- a/src/sidebar.rs\n+++ b/src/sidebar.rs\n@@ -40,7 +40,9 @@ pub fn sidebar(s: &State) -> El {\n   col()\n-    .w(WIDTH)\n+    .split(SplitView::new(\"sidebar\"))\n+    .min_w(MIN)\n+    .max_w(MAX)\n     .children(rows)\n".into(),
        path: "src/sidebar.rs".into(),
        truncated: false,
      },
      FileDiff {
        additions: 4,
        deletions: 0,
        patch: "diff --git a/src/split_view.rs b/src/split_view.rs\nnew file mode 100644\n--- /dev/null\n+++ b/src/split_view.rs\n@@ -0,0 +1,4 @@\n+pub struct SplitView {\n+  key: &'static str,\n+  width: f32,\n+}\n".into(),
        path: "src/split_view.rs".into(),
        truncated: false,
      },
    ],
  );

  s.diff.toggle(0);
}

pub(crate) fn launcher(s: &mut State) {
  inspector(s);

  s.diff.tab = Visibility::Hidden;
}

pub(crate) fn machine(s: &mut State) {
  demo(s);

  s.machine = Some(Machine {
    cpu: 100.0,
    disk: Capacity {
      total: 2_000_000_000_000,
      used: 1_912_000_000_000,
    },
    memory: Capacity {
      total: 64 << 30,
      used: 61 << 30,
    },
    ..demo::script::machine()
  });
}

pub(crate) fn no_turns(s: &mut State) {
  inspector(s);

  let thread = s
    .model
    .threads()
    .keys()
    .copied()
    .find(|thread| s.turns(*thread).is_empty())
    .unwrap();

  s.select(Selection::Thread(thread));

  s.preferences.pick(thread, Scope::Latest);

  s.error = None;
}

fn read(s: &mut State, thread: ThreadId, path: &str) {
  let text = demo::script::file(path);

  s.file.open(thread, path.into());

  s.file.load(
    FileContents::Text {
      text: text.into(),
      truncated: false,
    },
    u64::try_from(text.len()).unwrap_or_default(),
  );

  s.front = Surface::File;
}

pub(crate) fn review(s: &mut State) {
  const COMMENTS: [(Range<u32>, &str); 2] = [
    (
      41..43,
      "Can the sidebar keep its width when the window is narrow?",
    ),
    (44..44, "Do the rows still scroll?"),
  ];

  inspector(s);

  let thread = s.thread().unwrap();

  for (lines, text) in COMMENTS {
    let at = |line| LineRef::new(diff::Side::New, line);

    let range = LineRange {
      end: at(lines.end),
      file: 0,
      start: at(lines.start),
    };

    let quote = Quote::new(
      &s.diff.state.files()[0],
      range,
      DiffMode::Unified,
      Some(Scope::Changes),
    );

    let review = s.review_mut(thread);

    review.save();

    review.writing = Some(CommentBox {
      text: TextEdit::new(text),
      ..CommentBox::new(quote.unwrap())
    });
  }

  s.settle_review();
}

pub(crate) fn tool_diff(s: &mut State) {
  readme(s);

  let (run, index) = s
    .expanded
    .iter()
    .find_map(|key| {
      let (run, index) = key.strip_prefix("run-")?.split_once("/change-")?;
      Some((run.parse::<RunId>().ok()?, index.parse::<usize>().ok()?))
    })
    .unwrap();

  s.open_diff(Scope::Tool { index, run }, None);
}

pub(crate) fn turn(s: &mut State) {
  inspector(s);

  let thread = s.thread().unwrap();

  s.preferences.pick(thread, Scope::Latest);
}
