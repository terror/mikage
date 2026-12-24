use super::*;

tokens! {
  TextStyle;
  BODY = "body", TextStyle::new(14.0, 400.0).lh(22.75);
  CAPTION = "caption", TextStyle::new(12.0, 400.0).lh(16.0);
  DISPLAY = "display", TextStyle::new(28.0, 500.0).lh(34.0).tracking(-0.5);
  HEADING = "heading", TextStyle::new(14.0, 600.0).lh(22.0);
  LABEL = "label", TextStyle::new(12.0, 500.0).lh(16.0);
  MICRO = "micro", TextStyle::new(11.0, 500.0).lh(14.0).tracking(0.1);
  MONO = "mono", TextStyle::new(12.5, 400.0)
    .lh(20.0)
    .family(Family::SystemMono);
  MONO_SM = "mono-sm", TextStyle::new(11.5, 400.0)
    .lh(16.0)
    .family(Family::SystemMono)
    .features("'tnum' 1");
  ROW = "row", TextStyle::new(14.0, 400.0).lh(20.0);
  ROW_STRONG = "row-strong", TextStyle::new(14.0, 500.0).lh(20.0);
  TITLE = "title", TextStyle::new(15.0, 600.0).lh(22.0).tracking(-0.1);
  UI = "ui", TextStyle::new(13.0, 400.0).lh(16.0);
  UI_STRONG = "ui-strong", TextStyle::new(13.0, 500.0).lh(16.0);
}
