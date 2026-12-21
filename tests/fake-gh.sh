#!/bin/sh

set -eu

dir=$(git rev-parse --path-format=absolute --git-common-dir)

printf '%s\n' "$*" >> "$dir/gh.log"

if [ -f "$dir/gh-hang" ]; then
  exec sleep 60
fi

case "$1 $2" in
  'auth status')
    [ "$4" = github.com ]
    ;;
  'repo view')
    echo main
    ;;
  'pr view')
    if [ -f "$dir/gh-offline" ]; then
      echo 'error connecting to api.github.com' >&2
      exit 1
    fi
    if [ ! -f "$dir/pr.json" ]; then
      echo 'no pull requests found for branch' >&2
      exit 1
    fi
    cat "$dir/pr.json"
    ;;
  'pr create')
    title=fill
    while [ $# -gt 0 ]; do
      case $1 in
        --title) title=$2; shift ;;
      esac
      shift
    done
    printf '{"number":1,"state":"OPEN","title":"%s","url":"https://github.com/foo/bar/pull/1"}\n' "$title" > "$dir/pr.json"
    echo https://github.com/foo/bar/pull/1
    ;;
  *)
    exit 1
    ;;
esac
