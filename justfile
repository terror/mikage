set dotenv-load

export EDITOR := 'nvim'

default:
  just --list

alias f := fmt
alias r := run
alias t := test

[group: 'dev']
app:
  cargo build -p mikage -p mikage-ui
  ./target/debug/mikage-ui

[group: 'test']
e2e:
  cargo build -p mikage-ui
  cargo test -p mikage --test integration -- --ignored

[group: 'test']
bless:
  MIKAGE_BLESS=1 cargo nextest run -p mikage-orchestration formats

[group: 'dev']
build:
  cargo build

[group: 'check']
check: fmt-check clippy forbid layers spacing flows test-hygiene test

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
flows:
  ./bin/flows

[group: 'check']
forbid:
  ./bin/forbid

[group: 'check']
layers:
  ./bin/layers

[group: 'test']
mutants base='HEAD':
  git diff {{ base }} > target/mutants.diff
  cargo mutants --workspace --output target --test-tool nextest --in-diff target/mutants.diff

[group: 'dev']
live-shot:
  ./bin/live-shot

[group: 'dev']
readme-shot:
  ./bin/readme-shot

[group: 'dev']
run *args:
  cargo run {{ args }}

[group: 'check']
spacing:
  ./bin/spacing

[group: 'test']
test:
  cargo nextest run --workspace

[group: 'check']
test-hygiene:
  ./bin/test-hygiene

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
