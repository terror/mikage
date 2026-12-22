#!/bin/sh

trap '' TERM

read -r _

kill -s TERM 0

for _ in 1 2 3 4 5 6 7 8 9 10; do
  if ! ps -A -o pid= -o ppid= -o pgid= -o stat= | awk -v group=$$ '
    $1 != group && $2 != group && $3 == group && $4 !~ /^Z/ { found = 1 }
    END { exit !found }
  '; then
    break
  fi

  sleep 0.1
done

kill -s KILL 0
