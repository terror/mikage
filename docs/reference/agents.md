# Agents

mikage doesn't bring its own agent. It runs the ones you already use, with the
accounts you already have.

| Agent | Needs |
| --- | --- |
| Claude Code | `claude` and Node.js |
| Codex | `codex` and Node.js |
| Cursor | `cursor-agent` |
| OpenCode | `opencode` |
| Pi | `pi` |
| Antigravity | `agy` |
| Kiro | `kiro-cli` |
| fx | `fx` |

Install one the way its makers suggest, and mikage picks it up.

## Sign in

Open **Settings → Providers** to see which agents are ready. One that is signed
out shows how to fix it: a button, or a command to run in your terminal. Then
press Refresh.

## Give them your tools

Open **Settings → Tools** and press **Add server** to give every agent an MCP
server of your own: a name, then either a command to run or a URL. New threads
get it beside mikage's own tools; a thread that is already running keeps what
it started with. Tokens you enter as a secret variable or a header stay on
your machine, in `secrets.json` in mikage's data folder, and are never written
to the history.

Each server has a switch that turns it off without losing it. Removing one
forgets its tokens too.

Every agent gets servers that run a command. A server with a URL reaches the
agents that connect to MCP servers over HTTP.

Only you can add, change or remove a server, here or with `mikage config`. An
agent can't, whatever it is allowed to do otherwise: a server is a command that
would run outside its approvals.

```sh
mikage config set mcp.docs.url https://example.com/mcp
mikage config set mcp.docs.enabled false
```

## Choose one

The button by the message box picks the agent, its model and how hard it thinks.
A thread keeps the agent it started with, so to switch, start a new thread.
To change only the model, you can also type `/model` in the message box,
alone for the list or with part of a name.
