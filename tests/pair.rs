use super::*;

#[tokio::test]
async fn address_is_shown() {
  let tailscale = TestTailscale::default();

  tailscale.reply("status", STATUS);

  let output = Command::new(executable_path("mikage"))
    .args(["pair", "--port", "1", "--tailscale"])
    .arg(tailscale.program())
    .output()
    .await
    .unwrap();

  assert!(output.status.success());

  assert_eq!(
    String::from_utf8(output.stdout).unwrap(),
    indoc! {"
      \x1b[30;47m                                 \x1b[m
      \x1b[30;47m                                 \x1b[m
      \x1b[30;47m    █▀▀▀▀▀█  ▀█▀▀ ▀▄  █▀▀▀▀▀█    \x1b[m
      \x1b[30;47m    █ ███ █ █▄   ▄▀ ▀ █ ███ █    \x1b[m
      \x1b[30;47m    █ ▀▀▀ █ █ █▀██▀▄  █ ▀▀▀ █    \x1b[m
      \x1b[30;47m    ▀▀▀▀▀▀▀ █▄▀▄▀ ▀▄▀ ▀▀▀▀▀▀▀    \x1b[m
      \x1b[30;47m    ▀▄▀█▀█▀  ██▄█▀▄▀▀▄▀▀▀██      \x1b[m
      \x1b[30;47m    ▄▀ █▀ ▀ █▀▀ ▄ ▄▀▄▄███ ▀██    \x1b[m
      \x1b[30;47m    ▄▄▀▀█▀▀███▀ ▄▄   ▄▀ ▀█▀      \x1b[m
      \x1b[30;47m    █  ▀  ▀█▄ █ ▄█▀█  ▀██  ██    \x1b[m
      \x1b[30;47m    ▀  ▀  ▀▀▄▀  ▀ ▀▀█▀▀▀█▀▀▀     \x1b[m
      \x1b[30;47m    █▀▀▀▀▀█ ▄▀▄█▀ ▄▄█ ▀ █ ▀▀█    \x1b[m
      \x1b[30;47m    █ ███ █ ███▀▄▄▄██▀█▀█▀▀██    \x1b[m
      \x1b[30;47m    █ ▀▀▀ █ ▀▄  ▄█▀▄██▄ ▄▄  █    \x1b[m
      \x1b[30;47m    ▀▀▀▀▀▀▀ ▀▀▀ ▀ ▀▀ ▀  ▀ ▀▀▀    \x1b[m
      \x1b[30;47m                                 \x1b[m
      \x1b[30;47m                                 \x1b[m
      mikage://127.0.0.1:1
    "},
  );
}
