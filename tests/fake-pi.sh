#!/bin/sh

set -eu

asked=
held=
last=
late=
model=${MODEL-foo}
running=
session=foo
steered=
messages=0

while [ $# -gt 0 ]; do
  if [ "$1" = --session-id ]; then
    session=$2
    messages=1
  fi
  shift
done

reply() {
  printf '{"type":"response","id":"%s","command":"foo","success":true,"data":%s}\n' "$1" "$2"
}

chunk() {
  last=$1
  printf '{"type":"message_update","assistantMessageEvent":{"type":"text_delta","contentIndex":0,"delta":"%s"}}\n' "$1"
}

queue() {
  printf '{"type":"queue_update","steering":[%s],"followUp":[]}\n' "${1-}"
}

settled() {
  [ -n "$running" ] || return 0
  running=
  printf '{"type":"agent_settled","aborted":%s}\n' "$1"
}

steered() {
  queue '"foo"'
  reply "$1" '{"disposition":"queued"}'
  queue
}

while IFS= read -r line; do
  id=$(printf '%s\n' "$line" | sed -n 's/.*"id":"\([^"]*\)".*/\1/p')
  case "$line" in
    *'"type":"get_state"'*)
      if [ -n "$model" ]; then
        current="{\"id\":\"$model\",\"name\":\"Foo\",\"provider\":\"bar\"}"
      else
        current=null
      fi
      reply "$id" "{\"model\":$current,\"thinkingLevel\":\"off\",\"sessionId\":\"$session\",\"messageCount\":$messages}"
      ;;
    *'"type":"get_available_models"'*)
      reply "$id" '{"models":[{"id":"foo","name":"Foo","provider":"bar"},{"id":"baz","name":"Baz","provider":"bar"}]}'
      ;;
    *'"type":"get_available_thinking_levels"'*) reply "$id" '{"levels":["off"]}' ;;
    *'"type":"get_last_assistant_text"'*) reply "$id" "{\"text\":\"$last\"}" ;;
    *'"type":"get_commands"'*)
      reply "$id" '{"commands":[{"name":"foo","description":"bar","source":"prompt"},{"name":"baz","source":"extension"}]}'
      ;;
    *'"type":"set_model"'*)
      model=$(printf '%s\n' "$line" | sed -n 's/.*"modelId":"\([^"]*\)".*/\1/p')
      reply "$id" '{}'
      ;;
    *'"type":"abort"'*)
      if [ -n "$late" ]; then
        printf '{"type":"extension_ui_request","id":"bar","method":"confirm","title":"baz"}\n'
      else
        settled true
      fi
      reply "$id" null
      ;;
    *'"type":"clear_queue"'*) steered=; queue; reply "$id" '{"steering":[],"followUp":[]}' ;;
    *'"type":"extension_ui_response"'*)
      if [ -n "$asked" ]; then
        steered "$asked"
        asked=
        chunk bar
      fi
      if [ -n "$late" ]; then
        late=
        settled true
      else
        settled false
      fi
      ;;
    *'"type":"prompt"'*)
      case "$line" in
        *'"message":"/foo"'*) held=$id; continue ;;
      esac
      running=1
      reply "$id" '{"disposition":"started"}'
      if [ -n "$steered" ]; then
        steered=
        queue
      fi
      case "$line" in
        *'"message":"ask"'*)
          chunk ask
          printf '{"type":"extension_ui_request","id":"bar","method":"confirm","title":"baz"}\n'
          ;;
        *'echo"'*)
          chunk "$(printf '%s\n' "$line" | sed -n 's/.*"message":"\([^"]*\)".*/\1/p')"
          settled false
          ;;
        *'"message":"error"'*)
          printf '{"type":"message_end","message":{"role":"assistant","stopReason":"error","errorMessage":"bar"}}\n'
          settled false
          ;;
        *'"message":"late"'*) late=1; chunk late ;;
        *'"message":"retry"'*)
          printf '{"type":"message_end","message":{"role":"assistant","stopReason":"error","errorMessage":"bar"}}\n'
          printf '{"type":"message_end","message":{"role":"assistant","stopReason":"stop"}}\n'
          settled false
          ;;
        *'"message":"length"'*)
          printf '{"type":"message_end","message":{"role":"assistant","stopReason":"length"}}\n'
          settled false
          ;;
        *'"message":"model"'*) chunk "$model"; settled false ;;
        *'"message":"usage"'*)
          chunk bar
          printf '{"type":"message_end","message":{"role":"assistant","model":"%s","stopReason":"stop","usage":{"input":2,"output":4,"cacheRead":8,"cacheWrite":16,"reasoning":1,"totalTokens":30,"cost":{"input":0,"output":0,"cacheRead":0,"cacheWrite":0,"total":0.5}}}}\n' "$model"
          settled false
          ;;
        *'"message":"wait"'*) chunk wait ;;
        *'"message":"wake"'*)
          chunk bar
          settled false
          running=1
          printf '{"type":"agent_start"}\n'
          chunk woken
          settled false
          ;;
        *'"message":"foo"'* | *'"message":"bar"'* | *'"message":"baz"'*) chunk bar; settled false ;;
        *)
          printf '{"type":"message_end","message":{"role":"assistant","stopReason":"error","errorMessage":"unknown scenario"}}\n'
          settled false
          ;;
      esac
      ;;
    *'"type":"steer"'*)
      if [ -n "$held" ]; then
        queue '"foo"'
        reply "$id" '{"disposition":"queued"}'
        reply "$held" '{"disposition":"handled"}'
        held=
        steered=1
        continue
      fi
      case "$line" in
        *'"message":"ask"'*)
          asked=$id
          printf '{"type":"extension_ui_request","id":"bar","method":"confirm","title":"baz"}\n'
          ;;
        *'"message":"hold"'*) queue '"foo"'; reply "$id" '{"disposition":"queued"}' ;;
        *'"message":"wait"'*) steered "$id"; chunk wait ;;
        *'"message":"foo"'* | *'"message":"bar"'* | *'"message":"baz"'*) steered "$id"; chunk bar; settled false ;;
        *) reply "$id" '{"disposition":"unknown scenario"}' ;;
      esac
      ;;
  esac
done
