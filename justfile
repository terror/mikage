set dotenv-load

export EDITOR := 'nvim'

default:
  just --list

alias f := fmt
alias r := run
alias t := test

all: build test clippy fmt-check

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
check:
  cargo check

[group: 'check']
ci: test clippy forbid
  cargo fmt --all -- --check
  cargo update --locked --package mikage

[group: 'check']
clippy:
  cargo clippy --workspace --all-targets

[group: 'format']
fmt:
  cargo fmt

[group: 'format']
fmt-check:
  cargo fmt --all -- --check

[group: 'check']
forbid:
  ./bin/forbid

[group: 'dev']
run *args:
  cargo run {{ args }}

[group: 'test']
test:
  cargo test --workspace

[group: 'dev']
watch +COMMAND='test':
  cargo watch --clear --exec "{{COMMAND}}"
