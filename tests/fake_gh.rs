use {
  mikage_orchestration::FakeGh,
  std::{env, fs, path::PathBuf, process::ExitCode},
};

fn main() -> ExitCode {
  let state = PathBuf::from(env::var_os("FAKE_GH").unwrap());

  let mut gh = if state.exists() {
    serde_json::from_slice(&fs::read(&state).unwrap()).unwrap()
  } else {
    FakeGh::default()
  };

  let args = env::args().skip(1).collect::<Vec<String>>();

  let args = args.iter().map(String::as_str).collect::<Vec<&str>>();

  let result = gh.run(&args);

  fs::write(state, serde_json::to_vec(&gh).unwrap()).unwrap();

  match result {
    Ok(output) => {
      print!("{output}");
      ExitCode::SUCCESS
    }
    Err(error) => {
      eprintln!("{error}");
      ExitCode::FAILURE
    }
  }
}
