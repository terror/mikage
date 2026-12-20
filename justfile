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

[group: 'dev']
build:
  cargo build

[group: 'check']
check: fmt-check clippy forbid layers spacing flows test

[group: 'check']
ci: check
  cargo update --locked --package mikage
  shellcheck bin/*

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
  cargo mutants --test-tool nextest --in-diff target/mutants.diff

[group: 'dev']
run *args:
  cargo run {{ args }}

[group: 'check']
spacing:
  ./bin/spacing

[group: 'test']
test:
  cargo nextest run --workspace

[group: 'dev']
watch +COMMAND='test':
  cargo watch --clear --exec "{{COMMAND}}"
