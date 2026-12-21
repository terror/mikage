fn main() {
  if std::env::args().nth(1).as_deref() == Some("--version") {
    println!("mikage-ui {}", env!("CARGO_PKG_VERSION"));
    return;
  }

  mikage_ui::run();
}
