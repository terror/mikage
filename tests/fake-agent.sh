#!/bin/sh

set -eu

if [ "${1:-$0}" = login ]; then
  : > "$FAKE_AGENT_AUTH"
  exit 0
fi

if [ "$0" = text ] || [ "${1:-}" = text ]; then
  model=
  output=
  while [ $# -gt 0 ]; do
    case $1 in
      --model) model=$2; shift ;;
      --output-last-message) output=$2; shift ;;
    esac
    shift
  done
  prompt=$(cat)
  has() {
    printf '%s\n' "$prompt" | grep -qw "$1"
  }
  summaries=$(printf '%s\n' "$prompt" | sed -n 's/^Group \([0-9][0-9]*\)$/"Foo \1"/p' | paste -sd , -)
  if printf '%s\n' "$prompt" | grep -q 'change request content'; then
    lines=$(printf '%s\n' "$prompt" | grep -E '^(USER: |\+[a-z]| [0-9]+ files? changed)' | awk 'BEGIN { ORS = "\\n" } { print "- " $0 }')
    reply="{\"title\":\"Foo bar\",\"body\":\"## Summary\\n$lines\"}"
  elif has hang; then
    exec sleep 60
  elif has fail; then
    echo foo >&2
    exit 1
  elif printf '%s\n' "$prompt" | grep -q 'concise git commit messages'; then
    reply='{"subject":"Foo bar.","body":"- baz"}'
  elif has model; then
    reply="{\"model\":\"$model\"}"
  elif [ -n "$summaries" ]; then
    reply="{\"summaries\":[$summaries]}"
  else
    reply='{"title":"Foo bar"}'
  fi
  if [ -n "$output" ]; then
    printf '%s\n' "$reply" > "$output"
  else
    printf '%s\n' "$reply"
  fi
  exit 0
fi

asked=1
current=foo
cwd=
initialize='{"protocolVersion":1,"agentCapabilities":{"_meta":{"claudeCode":{}},"mcpCapabilities":{"http":true}}}'
late=
if [ -n "${FAKE_AGENT_AUTH:-}" ]; then
  initialize='{"protocolVersion":1,"agentCapabilities":{"mcpCapabilities":{"http":true},"auth":{"status":{}}},"authMethods":[{"id":"foo","name":"Foo","description":"bar"},{"type":"terminal","id":"baz","name":"Baz","args":["login"]}]}'
fi
model=foo
notices=
prompt=
session="foo-$$"
stuck=
token=
url=
wake=

send() {
  printf '%s\n' "$1"
}

reply() {
  send "{\"jsonrpc\":\"2.0\",\"id\":$1,\"result\":$2}"
}

update() {
  send "{\"jsonrpc\":\"2.0\",\"method\":\"session/update\",\"params\":{\"sessionId\":\"$session\",\"update\":$1}}"
}

chunk() {
  update "{\"sessionUpdate\":\"agent_message_chunk\",\"content\":{\"type\":\"text\",\"text\":\"$1\"}}"
}

field() {
  printf '%s\n' "$line" | sed -n "s/.*\"$1\":\"\([^\"]*\)\".*/\1/p"
}

finish() {
  if [ -n "$prompt" ]; then
    reply "$prompt" "{\"stopReason\":\"$1\"${2-}}"
    prompt=
  fi
}

options() {
  if [ -n "${FAKE_AGENT_REJECT:-}" ]; then
    printf '[{"id":"qux","name":"qux","category":"model","type":"select","currentValue":"%s","options":[{"value":"foo","name":"Foo"},{"value":"baz","name":"Baz"}]},' "$model"
  else
    printf '['
  fi
  printf '{"id":"foo","name":"bar",%s"type":"select","currentValue":"%s","options":[{"value":"foo","name":"Foo"},{"value":"baz","name":"Baz"}]}]' "${FAKE_AGENT_CATEGORY:+"\"category\":\"$FAKE_AGENT_CATEGORY\","}" "$1"
}

permission() {
  send "{\"jsonrpc\":\"2.0\",\"id\":\"ask\",\"method\":\"session/request_permission\",\"params\":{\"sessionId\":\"$session\",\"toolCall\":{\"toolCallId\":\"foo\",\"title\":\"bar\",\"kind\":\"execute\",\"rawInput\":{\"command\":\"bar\"}},\"options\":[{\"optionId\":\"allow\",\"name\":\"Allow\",\"kind\":\"allow_once\"},{\"optionId\":\"reject\",\"name\":\"Reject\",\"kind\":\"reject_once\"}]}}"
}

jobs() {
  if [ -n "$notices" ]; then
    send "{\"jsonrpc\":\"2.0\",\"method\":\"_claude/sdkMessage\",\"params\":{\"sessionId\":\"foo\",\"message\":{\"type\":\"system\",\"subtype\":\"background_tasks_changed\",\"tasks\":$1}}}"
  fi
}

mcp() {
  response=$(
    curl --silent --show-error \
      --header "Authorization: Bearer $token" \
      --header 'Accept: application/json, text/event-stream' \
      --header 'Content-Type: application/json' \
      --data "{\"jsonrpc\":\"2.0\",\"id\":0,\"method\":\"tools/call\",\"params\":{\"name\":\"$1\",\"arguments\":{}}}" \
      "$url"
  )
  chunk "$(printf '%s\n' "$response" | sed -nE 's/.*"text":"(([^"\\]|\\.)*)".*/\1/p')"
}

settle() {
  wake=
  update '{"sessionUpdate":"usage_update","used":53000,"size":200000,"cost":{"amount":0.5,"currency":"USD"},"_meta":{"_claude/model":"foo"}}'
}

woken() {
  update '{"sessionUpdate":"tool_call_update","toolCallId":"bar","status":"completed"}'
  chunk notice
  update '{"sessionUpdate":"tool_call","toolCallId":"baz","title":"Read baz","kind":"read","status":"completed","_meta":{"claudeCode":{"parentToolUseId":"bar"}}}'
  if [ -n "$notices" ]; then
    send '{"jsonrpc":"2.0","method":"_claude/sdkMessage","params":{"sessionId":"foo","message":{"type":"system","subtype":"task_notification","summary":"baz"}}}'
  fi
  jobs '[]'
  printf 'bar\n' > "$cwd/foo"
  update '{"sessionUpdate":"tool_call","toolCallId":"foo","title":"Read foo","kind":"read","status":"completed"}'
  if [ "$wake" = once ]; then
    update '{"sessionUpdate":"agent_message_chunk","messageId":"foo","content":{"type":"text","text":"woken"}}'
    settle
  fi
}

start() {
  scenario=${1%% *}
  argument=${1#"$scenario"}
  argument=${argument# }

  case $scenario in
    ask)
      chunk ask
      permission
      if [ -n "$argument" ]; then
        asked=2
        permission
        chunk "$argument"
      fi
      ;;
    commands)
      update '{"sessionUpdate":"available_commands_update","availableCommands":[{"name":"foo","description":"bar"}]}'
      finish end_turn
      ;;
    config)
      update "{\"sessionUpdate\":\"config_option_update\",\"configOptions\":$(options foo)}"
      finish end_turn
      ;;
    crash)
      chunk bar
      exit 1
      ;;
    echo)
      chunk "$(printf '%s\n' "$line" | grep -oE '"text":"([^"\\]|\\.)*"' | sed -E 's/^"text":"(.*)"$/\1/' | paste -sd ' ' -)"
      finish end_turn
      ;;
    expire)
      permission
      finish end_turn
      ;;
    fail)
      send "{\"jsonrpc\":\"2.0\",\"id\":$prompt,\"error\":{\"code\":-32603,\"message\":\"foo\"}}"
      prompt=
      ;;
    flood)
      i=0
      while [ "$i" -lt "$argument" ]; do
        chunk bar
        i=$((i + 1))
      done
      finish end_turn
      ;;
    hang)
      if [ -n "$argument" ]; then
        exec 3> "$argument"
        echo hang >&3
      fi
      sleep 60 &
      chunk "hang $$ $!"
      wait
      ;;
    late)
      late=1
      chunk late
      ;;
    link)
      chunk "$(printf '%s\n' "$line" | grep -oE '"uri":"[^"]*"' | sed -E 's/^"uri":"(.*)"$/\1/' | paste -sd ' ' -)"
      finish end_turn
      ;;
    mcp)
      mcp "$argument"
      finish end_turn
      ;;
    option)
      chunk "$current"
      finish end_turn
      ;;
    mode)
      update "{\"sessionUpdate\":\"current_mode_update\",\"currentModeId\":\"$argument\"}"
      finish end_turn
      ;;
    steps)
      for name in foo bar baz; do
        update "{\"sessionUpdate\":\"tool_call\",\"toolCallId\":\"$name\",\"title\":\"Read $name\",\"kind\":\"read\",\"status\":\"completed\"}"
      done
      chunk foo
      update '{"sessionUpdate":"tool_call","toolCallId":"qux","title":"Read qux","kind":"read","status":"completed"}'
      finish end_turn
      ;;
    stuck)
      stuck=1
      chunk stuck
      ;;
    tool)
      printf 'bar\n' > "$cwd/foo"
      update "{\"sessionUpdate\":\"tool_call\",\"toolCallId\":\"foo\",\"title\":\"Write foo\",\"kind\":\"edit\",\"status\":\"in_progress\",\"locations\":[{\"path\":\"$cwd/foo\"}],\"content\":[{\"type\":\"diff\",\"path\":\"$cwd/foo\",\"oldText\":null,\"newText\":\"bar\\n\"}]}"
      update '{"sessionUpdate":"tool_call_update","toolCallId":"foo","status":"completed"}'
      finish end_turn
      ;;
    quota)
      for used in 1 1 2; do
        send "{\"jsonrpc\":\"2.0\",\"method\":\"quota/status_update\",\"params\":{\"pools\":[{\"poolId\":\"foo\",\"label\":\"Foo\",\"meters\":[{\"meterId\":\"bar\",\"label\":\"Bar\",\"usedPercent\":$used,\"window\":\"PT5H\",\"resetsAt\":\"2026-12-25T19:00:00.000Z\"}]}]}}"
      done
      chunk bar
      finish end_turn
      ;;
    usage)
      update '{"sessionUpdate":"usage_update","used":53000,"size":200000}'
      if [ -n "$argument" ]; then
        update "{\"sessionUpdate\":\"usage_update\",\"used\":53000,\"size\":200000,\"cost\":{\"amount\":$argument,\"currency\":\"USD\"}}"
      fi
      chunk bar
      finish end_turn ',"usage":{"inputTokens":2,"outputTokens":4,"cachedReadTokens":8,"cachedWriteTokens":16,"totalTokens":30},"_meta":{"quota":{"model_usage":[{"model":"foo","token_count":{"totalTokens":30}}]}}'
      ;;
    wait)
      chunk wait
      ;;
    wake)
      wake=${argument:-once}
      chunk bar
      jobs '[{"task_id":"foo","task_type":"local_bash","description":"baz","start_time":1},{"task_id":"bar","task_type":"local_bash","description":"bar","ambient":true}]'
      finish end_turn
      ;;
    foo | bar | baz | '<task_result')
      chunk bar
      finish end_turn
      ;;
    *)
      send "{\"jsonrpc\":\"2.0\",\"id\":$prompt,\"error\":{\"code\":-32603,\"message\":\"unknown scenario \`$scenario\`\"}}"
      prompt=
      ;;
  esac
}

while IFS= read -r line; do
  id=$(printf '%s\n' "$line" | sed -n 's/^{"jsonrpc":"2.0","id":\([0-9][0-9]*\),.*/\1/p')
  method=$(field method)
  printf '%s\n' "${method:-response}" >&2
  case $method in
    auth/status)
      if [ -e "$FAKE_AGENT_AUTH" ]; then
        reply "$id" '{"state":"authenticated","accounts":[{"label":"bar"},{"label":"foo","active":true}]}'
      else
        reply "$id" '{"state":"unauthenticated"}'
      fi
      ;;
    authenticate)
      if ( : > "$FAKE_AGENT_AUTH" ) 2> /dev/null; then
        reply "$id" '{}'
      else
        send "{\"jsonrpc\":\"2.0\",\"id\":$id,\"error\":{\"code\":-32000,\"message\":\"foo\"}}"
      fi
      ;;
    initialize)
      reply "$id" "${FAKE_AGENT_INITIALIZE:-$initialize}"
      ;;
    session/cancel)
      if [ -n "$late" ]; then
        late=
        permission
      elif [ "$wake" = hold ]; then
        chunk stopped
        settle
      elif [ -z "$stuck" ]; then
        finish cancelled
      fi
      ;;
    session/load)
      session=$(field sessionId)
      chunk history
      update '{"sessionUpdate":"available_commands_update","availableCommands":[{"name":"foo","description":"bar"}]}'
      reply "$id" "{\"configOptions\":$(options foo)}"
      ;;
    session/new)
      cwd=$(field cwd)
      case $line in
        *'"subtype":"task_notification"'*) notices=1 ;;
      esac
      url=$(field url)
      token=$(printf '%s\n' "$line" | sed -n 's/.*"Bearer \([^"]*\)".*/\1/p')
      if [ -n "${FAKE_AGENT_ERROR:-}" ]; then
        send "{\"jsonrpc\":\"2.0\",\"id\":$id,\"error\":$FAKE_AGENT_ERROR}"
      elif [ -n "${FAKE_AGENT_AUTH:-}" ] && [ ! -e "$FAKE_AGENT_AUTH" ]; then
        send "{\"jsonrpc\":\"2.0\",\"id\":$id,\"error\":{\"code\":-32000,\"message\":\"Authentication required\"}}"
      elif [ -n "${FAKE_AGENT_MODES:-}" ]; then
        reply "$id" "{\"sessionId\":\"$session\",\"modes\":$FAKE_AGENT_MODES}"
      else
        reply "$id" "{\"sessionId\":\"$session\",\"configOptions\":$(options foo)}"
      fi
      ;;
    session/prompt)
      prompt=$id
      start "$(field text)"
      ;;
    session/set_config_option)
      value=$(field value)
      if [ "$(field configId)" = qux ]; then
        model=$value
        reply "$id" "{\"configOptions\":$(options "$current")}"
      elif [ "$value" = "${FAKE_AGENT_REJECT:-}" ] && [ "$model" != "$value" ]; then
        send "{\"jsonrpc\":\"2.0\",\"id\":$id,\"error\":{\"code\":-32602,\"message\":\"foo\"}}"
      else
        current=$value
        reply "$id" "{\"configOptions\":$(options "$current")}"
        if [ -n "$wake" ]; then
          woken
        fi
      fi
      ;;
    session/set_mode)
      reply "$id" '{}'
      ;;
    '')
      asked=$((asked - 1))
      if [ "$asked" -le 0 ]; then
        case $(field optionId) in
          allow*) finish end_turn ;;
          '') finish cancelled ;;
          *) finish refusal ;;
        esac
      fi
      ;;
  esac
done
