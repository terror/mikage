use super::*;

pub(crate) fn attachments(s: &mut State) {
  let mut demo = opened(s);

  let project = s.project().unwrap();

  let (thread, session) =
    thread(s, demo.spare(), project, "Match the hero", None);

  let attachment = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icon.png")
    .parse::<Attachment>()
    .unwrap();

  Turn::new(session, "Match the hero to this.", MINUTE)
    .attach(attachment.clone())
    .completed(
      20 * SECOND,
      vec![message("Matched the spacing and colours.")],
    )
    .play(s, unix_ms());

  s.select(Selection::Thread(thread));

  s.attach(s.selection, [attachment]);

  s.composed_mut().text =
    TextEdit::new("Keep the spacing from the screenshot.");
}

pub(crate) fn reply_image(s: &mut State) {
  let mut demo = opened(s);

  let project = s.project().unwrap();

  let (thread, session) =
    thread(s, demo.spare(), project, "Draw the app icon", None);

  Turn::new(session, "Draw the app icon and show it to me.", MINUTE)
    .completed(
      20 * SECOND,
      vec![message(concat!(
        "Here is the icon at 512 pixels:\n\n![The app icon](<",
        env!("CARGO_MANIFEST_DIR"),
        "/assets/icon.png>)\n\nIt keeps the ghost centred on a dark square.",
      ))],
    )
    .play(s, unix_ms());

  s.select(Selection::Thread(thread));
}

pub(crate) fn reply_video(s: &mut State) {
  let mut demo = opened(s);

  let project = s.project().unwrap();

  let (thread, session) =
    thread(s, demo.spare(), project, "Record the animation", None);

  Turn::new(session, "Record the animation and show it to me.", MINUTE)
    .completed(
      20 * SECOND,
      vec![message(concat!(
        "Here is the recording:\n\n![The animation](<",
        env!("CARGO_MANIFEST_DIR"),
        "/assets/clip.mp4>)\n\nThe dot crosses the frame in two seconds.",
      ))],
    )
    .play(s, unix_ms());

  s.select(Selection::Thread(thread));
}

pub(crate) fn video(s: &mut State) {
  let mut demo = opened(s);

  let project = s.project().unwrap();

  let (thread, session) =
    thread(s, demo.spare(), project, "Match the motion", None);

  let attachments = [
    concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icon.png"),
    concat!(env!("CARGO_MANIFEST_DIR"), "/assets/clip.mp4"),
  ]
  .map(|path| path.parse::<Attachment>().unwrap());

  Turn {
    attachments: attachments.to_vec(),
    ..Turn::new(session, "Match the motion in this recording.", MINUTE)
  }
  .completed(20 * SECOND, vec![message("Matched the easing and timing.")])
  .play(s, unix_ms());

  s.select(Selection::Thread(thread));

  s.attach(s.selection, attachments);

  s.composed_mut().text = TextEdit::new("Slow the bounce down a little.");
}

pub(crate) fn video_viewer(s: &mut State) {
  video(s);

  let items = s.composed_mut().attachments.clone();

  s.open_viewer(items, 1);
}
