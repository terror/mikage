set dotenv-load

export EDITOR := 'nvim'

default:
  just --list

alias f := fmt
alias t := test

all: build test clippy fmt-check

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
  cargo clippy --all --all-targets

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
mutants *ARGS:
  HEGEL_DEFAULT_PROFILE=mutants cargo mutants --workspace {{ARGS}}

[group: 'test']
netem:
  docker build --tag mikage-netem - < Dockerfile
  docker run \
    --cap-add NET_ADMIN \
    --rm \
    --volume {{justfile_directory()}}:/src \
    --volume mikage-cargo:/root/.cargo/registry \
    --volume mikage-target:/target \
    mikage-netem \
    cargo test --all -- --ignored netem

[group: 'test']
test:
  cargo test --all

[group: 'dev']
watch +COMMAND='test':
  cargo watch --clear --exec "{{COMMAND}}"
