use {
  clap::Parser,
  std::{path::PathBuf, process::ExitCode},
};

#[derive(Parser)]
#[command(version)]
struct Arguments {
  #[arg(allow_hyphen_values = true, hide = true, trailing_var_arg = true)]
  rune: Vec<String>,
  #[arg(hide = true, long)]
  verify_update: Option<PathBuf>,
}

fn main() -> ExitCode {
  mikage_ui::handoff();

  if let Some(manifest) = Arguments::parse().verify_update {
    return mikage_ui::verify(&manifest);
  }

  mikage_ui::run();

  ExitCode::SUCCESS
}
