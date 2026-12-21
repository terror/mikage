use clap::Parser;

#[derive(Parser)]
#[command(version)]
struct Arguments {
  #[arg(allow_hyphen_values = true, hide = true, trailing_var_arg = true)]
  rune: Vec<String>,
}

fn main() {
  Arguments::parse();

  mikage_ui::run();
}
