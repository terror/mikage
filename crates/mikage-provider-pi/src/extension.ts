import { readFileSync, rmSync } from "node:fs";

const receive = () => {
  const path = process.env.MIKAGE_HANDOFF!;

  delete process.env.MIKAGE_HANDOFF;

  const handoff = JSON.parse(readFileSync(path, "utf8"));

  rmSync(path);

  return handoff;
};

export default function (pi: any) {
  const { instructions, servers, token, url } = ((
    globalThis as any
  ).mikageHandoff ??= receive());

  if (url && token) {
    pi.registerMcpServer("mikage", {
      description: "Delegate tasks to other agents and message related threads",
      exposure: "deferred",
      headers: { Authorization: "Bearer " + token },
      toolExposure: { cancel_task: "direct", delegate_task: "direct" },
      url,
    });
  }

  for (const [name, config] of Object.entries(servers)) {
    try {
      pi.registerMcpServer(name, config);
    } catch (error) {
      console.error(`mikage: MCP server ${name} was not added: ${error}`);
    }
  }

  if (instructions) {
    pi.on("before_agent_start", async (event: any) => {
      event.systemPromptOptions.sections.mikage = instructions;
    });
  }

  const safe = new Set(["find", "grep", "ls", "read"]);

  const describe = (event: any) => {
    const input = event.input ?? {};
    const target = input.command ?? input.path ?? input.file_path;
    return target ? `${event.toolName} ${target}` : event.toolName;
  };

  pi.on("tool_call", async (event: any, ctx: any) => {
    if (
      safe.has(event.toolName) ||
      event.toolName.startsWith("mcp__mikage__")
    ) {
      return;
    }

    const allowed = await ctx.ui.confirm(describe(event), "mikage-tool");

    if (!allowed) {
      return { block: true, reason: "The user declined this tool call" };
    }
  });
}
