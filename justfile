set dotenv-load

export EDITOR := 'nvim'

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
update-changelog:
  echo >> CHANGELOG.md
  git log --pretty='format:- %s' >> CHANGELOG.md

[group: 'dev']
watch +COMMAND='test':
  cargo watch --clear --exec "{{COMMAND}}"

[group: 'dev']
web-demo:
  bin/web-demo
