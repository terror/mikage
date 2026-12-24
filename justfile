set dotenv-load

default:
  just --list

alias f := fmt
alias r := run
alias t := test

[group: 'dev']
app *args:
  bin/app {{ args }}

[group: 'test']
e2e:
  cargo build --workspace --bins
  cargo nextest run --workspace --profile e2e

[group: 'test']
bless:
  MIKAGE_BLESS=1 cargo nextest run -p mikage-orchestration -p mikage-storage formats migration::tests::names

[group: 'dev']
build:
  cargo build

[group: 'release']
bump version:
  cargo set-version --workspace {{ version }}

[group: 'check']
check: fmt-check clippy forbid test

[group: 'check']
ci: check shellcheck
  cargo update --locked --package mikage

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
  bin/forbid

[group: 'test']
mutants base='HEAD':
  bin/mutants {{ base }}

[group: 'dev']
live-shot *args:
  bin/screenshot live {{ args }}

[group: 'release']
publish:
  bin/publish

[group: 'dev']
readme-shot *args:
  bin/screenshot readme {{ args }}

[group: 'dev']
run *args:
  cargo run {{ args }}

[group: 'check']
shellcheck:
  shellcheck bin/* crates/mikage-provider/src/process_group.sh

[group: 'test']
test:
  cargo nextest run --workspace

[group: 'test']
test-release-workflow:
  git tag --force test-release
  git push --force origin test-release

[group: 'test']
test-update:
  bin/test-update

[group: 'dev']
watch +COMMAND='test':
  cargo watch --clear --exec "{{COMMAND}}"

[group: 'dev']
web-demo:
  bin/web-demo
