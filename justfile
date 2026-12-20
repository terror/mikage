set dotenv-load

export EDITOR := 'nvim'

default:
  just --list

alias f := fmt
alias r := run
alias t := test

[group: 'dev']
app *args:
  #!/usr/bin/env bash
  set -euo pipefail
  cargo build -p mikage -p mikage-ui
  if [[ $(uname) != Darwin ]]; then
    exec target/debug/mikage-ui {{ args }}
  fi
  contents=target/debug/mikage.app/Contents
  mkdir -p "$contents/MacOS"
  ln -f target/debug/mikage target/debug/mikage-ui "$contents/MacOS"
  cp crates/mikage-ui/assets/Info.plist "$contents"
  plutil -replace CFBundleIdentifier -string io.github.terror.mikage.dev "$contents/Info.plist"
  exec "$contents/MacOS/mikage-ui" {{ args }}

[group: 'test']
e2e:
  cargo build --workspace --bins
  cargo test --workspace --test integration -- --ignored

[group: 'test']
bless:
  MIKAGE_BLESS=1 cargo nextest run -p mikage-orchestration formats

[group: 'dev']
build:
  cargo build

[group: 'release']
bump version:
  cargo set-version --workspace {{ version }}

[group: 'check']
check: fmt-check clippy forbid test

[group: 'check']
ci: check
  cargo update --locked --package mikage
  shellcheck bin/* tests/fake-agent.sh tests/fake-pi.sh

[group: 'check']
clippy:
  cargo clippy --workspace --all-targets -- --deny warnings

[group: 'format']
fmt:
  cargo fmt

[group: 'format']
fmt-check:
  cargo fmt --all -- --check

[group: 'check']
forbid:
  ./bin/forbid

[group: 'test']
mutants base='HEAD':
  git diff {{ base }} > target/mutants.diff
  cargo mutants \
    --in-diff target/mutants.diff \
    --in-place \
    --output target \
    --package mikage-orchestration \
    --package mikage-protocol \
    --package mikage-provider \
    --package mikage-provider-acp \
    --package mikage-provider-pi \
    --package mikage-storage \
    --test-tool nextest

[group: 'dev']
live-shot:
  ./bin/live-shot

[group: 'release']
publish:
  ./bin/publish

[group: 'dev']
readme-shot:
  ./bin/readme-shot

[group: 'dev']
run *args:
  cargo run {{ args }}

[group: 'test']
test:
  cargo nextest run --workspace

[group: 'test']
test-release-workflow:
  -git tag -d test-release
  -git push origin :test-release
  git tag test-release
  git push origin test-release

[group: 'release']
update-changelog version:
  #!/usr/bin/env bash
  set -euo pipefail
  release="## [{{ version }}](https://github.com/terror/mikage/releases/tag/{{ version }}) - $(date +%F)"
  commits=$(git log --pretty='format:- %s' "$(git describe --tags --abbrev=0)..HEAD")
  releases=$(tail -n +4 CHANGELOG.md)
  printf 'Changelog\n=========\n\n%s\n\n%s\n\n%s\n' "$release" "$commits" "$releases" > CHANGELOG.md

[group: 'dev']
watch +COMMAND='test':
  cargo watch --clear --exec "{{COMMAND}}"

[group: 'dev']
web-demo:
  #!/usr/bin/env bash
  set -euo pipefail
  manifest=$(cargo metadata --format-version 1 | jq -r '.packages[] | select(.name == "rune") | .manifest_path')
  rune=$(dirname "$(dirname "$(dirname "$manifest")")")
  RUSTC=$(rustup which rustc) "$rune/scripts/web-build.sh" mikage-web --size --out www/public/demo
  ./bin/demo-loading
