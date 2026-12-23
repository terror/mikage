export default function (pi: any) {
  const url = process.env.MIKAGE_MCP_URL;

  const token = process.env.MIKAGE_MCP_TOKEN;

  if (url && token) {
    pi.registerMcpServer("mikage", {
      description: "Delegate tasks to other agents and message related threads",
      exposure: "deferred",
      headers: { Authorization: "Bearer " + token },
      toolExposure: { cancel_task: "direct", delegate_task: "direct" },
      url,
    });
  }

  const servers = process.env.MIKAGE_MCP_SERVERS;

  if (servers) {
    for (const [name, config] of Object.entries(JSON.parse(servers))) {
      try {
        pi.registerMcpServer(name, config);
      } catch (error) {
        console.error(`mikage: MCP server ${name} was not added: ${error}`);
      }
    }
  }

  const instructions = process.env.MIKAGE_INSTRUCTIONS;

  if (instructions) {
    pi.on("before_agent_start", async (event: any) => {
      event.systemPromptOptions.sections.mikage = instructions;
    });
  }

  let mode = "full-access";

  pi.registerCommand("mikage-mode", {
    description: "Set whether mikage asks before tools run",
    handler: async (args: string) => {
      mode = args.trim();
    },
  });

  const safe = new Set(["find", "grep", "ls", "read"]);

  const describe = (event: any) => {
    const input = event.input ?? {};
    const target = input.command ?? input.path ?? input.file_path;
    return target ? `${event.toolName} ${target}` : event.toolName;
  };

  pi.on("tool_call", async (event: any, ctx: any) => {
    if (
      mode !== "manual" ||
      safe.has(event.toolName) ||
      event.toolName.startsWith("mcp__mikage__")
    ) {
      return;
    }

    const allowed = await ctx.ui.confirm(describe(event), "");

    if (!allowed) {
      return { block: true, reason: "The user declined this tool call" };
    }
  });
}
