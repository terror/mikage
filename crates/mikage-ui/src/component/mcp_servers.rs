use super::*;

const CHROME: f32 = 280.0;

const WIDTH: f32 = 640.0;

pub(crate) fn form(
  theme: &Theme,
  [window, height]: [f32; 2],
  form: &McpForm,
) -> El {
  let p = theme.palette;

  let lens = provider::lens(|s: &mut State| {
    Some(&mut s.overlays.form_mut::<McpForm>()?.instance)
  });

  let identity = form.editing.is_none().then(|| {
    let kinds = McpKind::ALL.into_iter().map(|kind| {
      settings::choice(
        theme,
        format!("mcp-form/kind-{}", kind.name().to_lowercase()),
        kind.name(),
        kind == form.kind,
      )
      .on_press(move |s: &mut State| {
        if let Some(form) = s.overlays.form_mut::<McpForm>()
          && form.kind != kind
        {
          form.instance.variables.clear();
          form.kind = kind;
        }
      })
    });

    [
      provider::block(
        theme,
        "Name",
        "Names the server in settings, the CLI and the agent's tools. \
         Lowercase letters, digits, - and _.",
        provider::input(
          theme,
          "mcp-form/name".into(),
          "Name",
          &form.name,
          "e.g. docs",
          |s: &mut State| Some(&mut s.overlays.form_mut::<McpForm>()?.name),
        ),
      ),
      settings::setting(
        theme,
        "Connect with",
        "A command each agent starts, or a URL it connects to.",
        row().gap(space::SPACE_1).children(kinds),
      ),
    ]
  });

  let fields = match form.kind {
    McpKind::Command => vec![
      provider::block(
        theme,
        "Command",
        "The executable to run, a name on PATH or a path.",
        provider::input(
          theme,
          "mcp-form/command".into(),
          "Command",
          &form.instance.program,
          "npx",
          |s: &mut State| {
            Some(&mut s.overlays.form_mut::<McpForm>()?.instance.program)
          },
        ),
      ),
      provider::arguments(theme, "mcp-form", &form.instance, &lens),
      provider::variables(
        theme,
        "mcp-form",
        &form.instance,
        &lens,
        [
          "Environment variables",
          "Settings for the server's process. Secret values stay on the \
           server, out of the event log.",
        ],
      ),
    ],
    McpKind::Url => vec![
      provider::block(
        theme,
        "URL",
        "The server's streamable HTTP address.",
        provider::input(
          theme,
          "mcp-form/url".into(),
          "URL",
          &form.url,
          "https://",
          |s: &mut State| Some(&mut s.overlays.form_mut::<McpForm>()?.url),
        ),
      ),
      headers(theme, form),
    ],
  };

  let error = form.instance.phase.refusal().map(|refusal| {
    text(refusal.to_owned())
      .key("mcp-form-error")
      .font(typography::CAPTION)
      .color(p.danger)
      .wrap()
      .w_full()
  });

  let (title, action) = match &form.editing {
    Some(server) => (format!("Edit {server}"), "Save"),
    None => ("Add MCP server".to_owned(), "Add server"),
  };

  let save = Button::new("mcp-form-save", action)
    .variant(ButtonVariant::Primary)
    .build(theme)
    .on_press(State::submit_dialog);

  dialog::shell(
    theme,
    "mcp-form",
    [WIDTH, window],
    col()
      .gap(space::SPACE_4)
      .child(dialog::heading(
        theme,
        &title,
        "Every new agent session gets it beside mikage's own tools.",
      ))
      .child(
        col()
          .w_full()
          .radius(radius::LG)
          .box_shadow(shadow::ring(p.line))
          .child(
            col()
              .key("mcp-form-fields")
              .w_full()
              .max_h((height - CHROME).max(CHROME / 2.0))
              .children(
                identity
                  .into_iter()
                  .flatten()
                  .chain(fields)
                  .enumerate()
                  .flat_map(|(index, row)| {
                    (index > 0)
                      .then(|| hairline(p.line))
                      .into_iter()
                      .chain([row])
                  }),
              )
              .scroll(ScrollSpec::default()),
          ),
      )
      .children(error),
    [dialog::cancel(theme, "mcp-form"), save],
  )
}

fn headers(theme: &Theme, form: &McpForm) -> El {
  let p = theme.palette;

  let rows =
    form
      .instance
      .variables
      .iter()
      .enumerate()
      .map(|(index, variable)| {
        let name = provider::input(
          theme,
          format!("mcp-form/header-{index}/name"),
          "Header name",
          &variable.name,
          "Authorization",
          move |s: &mut State| {
            Some(
              &mut s
                .overlays
                .form_mut::<McpForm>()?
                .instance
                .variable(index)
                .name,
            )
          },
        )
        .w(provider::NAME);

        let value = field::field(theme).grow(1.0).shrink().min_w(0.0).child(
          secret_input(&variable.hidden, typography::UI)
            .key(format!("mcp-form/header-{index}/value"))
            .label("Header value")
            .placeholder("Stored on the server".to_owned(), p.ink_tertiary)
            .color(p.ink)
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .on_secret_edit_opt(move |s: &mut State| {
              Some(
                &mut s
                  .overlays
                  .form_mut::<McpForm>()?
                  .instance
                  .variable(index)
                  .hidden,
              )
            }),
        );

        row()
          .w_full()
          .gap(space::SPACE_2)
          .center_y()
          .child(name)
          .child(value)
          .child(
            provider::remove(theme, format!("mcp-form/header-{index}/remove"))
              .on_press(move |s: &mut State| {
                if let Some(form) = s.overlays.form_mut::<McpForm>()
                  && index < form.instance.variables.len()
                {
                  form.instance.variables.remove(index);
                }
              }),
          )
      });

  provider::block(
    theme,
    "Headers",
    "Sent with every request, such as Authorization. Values stay on the \
     server, out of the event log.",
    col().w_full().gap(space::SPACE_2).children(rows).child(
      row().child(
        provider::add(theme, "mcp-form/add-header".into(), "Add header")
          .on_press(|s: &mut State| {
            if let Some(form) = s.overlays.form_mut::<McpForm>() {
              form.instance.variables.push(Variable::stored(""));
            }
          }),
      ),
    ),
  )
}

pub(crate) fn mcp_servers(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let servers = s.model.settings().mcp_servers();

  let header = row()
    .w_full()
    .gap(space::SPACE_3)
    .center_y()
    .child(settings::heading(theme, Pane::Tools.setting()).grow(1.0))
    .child(
      Button::new("mcp-add", "Add server")
        .size(ButtonSize::Sm)
        .variant(ButtonVariant::Outline)
        .build(theme)
        .on_press(State::add_mcp_server),
    );

  let intro = text(
    "Every new agent session gets these servers beside mikage's own tools. \
     A server with a URL reaches only the agents that connect to MCP servers \
     over HTTP.",
  )
  .font(typography::CAPTION)
  .color(p.ink_secondary)
  .wrap()
  .w_full()
  .px(space::SPACE_4);

  let empty = servers.is_empty().then(|| {
    col()
      .key("mcp-empty")
      .w_full()
      .px(space::SPACE_4)
      .py(space::SPACE_8)
      .gap(space::SPACE_1)
      .items_center()
      .child(
        text("No MCP servers")
          .font(typography::ROW_STRONG)
          .color(p.ink),
      )
      .child(
        text("Use Add server to add one.")
          .font(typography::CAPTION)
          .color(p.ink_secondary),
      )
  });

  col()
    .w_full()
    .gap(space::SPACE_3)
    .child(header)
    .child(intro)
    .child(settings::group(
      theme,
      servers.iter().map(|info| server(theme, info)).chain(empty),
    ))
}

fn server(theme: &Theme, info: &McpServerInfo) -> El {
  let p = theme.palette;

  let name = &info.name;

  let address = info.transport.address();

  let toggle = {
    let name = name.clone();

    switch::switch(
      theme,
      format!("mcp-{name}/enabled"),
      info.enabled,
      if info.enabled { "Turn off" } else { "Turn on" },
    )
    .on_press(move |s: &mut State| s.toggle_mcp_server(&name))
  };

  let edit = {
    let name = name.clone();

    icon_button::icon_button(
      theme,
      format!("mcp-{name}/edit"),
      &glyph::PENCIL,
      28.0,
      &format!("Edit {name}"),
    )
    .on_press(move |s: &mut State, tx: &mut Tx| {
      s.edit_mcp_server(&name, tx);
    })
  };

  let remove = {
    let name = name.clone();

    icon_button::icon_button(
      theme,
      format!("mcp-{name}/remove"),
      &glyph::TRASH,
      28.0,
      &format!("Remove {name}"),
    )
    .on_press(move |s: &mut State| {
      s.overlays.dialog =
        Some(Dialog::Confirm(Confirm::McpServer(name.clone())));
    })
  };

  row()
    .key(format!("mcp-{name}"))
    .w_full()
    .px(space::SPACE_4)
    .py(space::SPACE_3)
    .gap(space::SPACE_2)
    .center_y()
    .child(
      col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(space::SPACE_1)
        .child(
          text(name.to_string())
            .font(typography::ROW_STRONG)
            .color(if info.enabled { p.ink } else { p.ink_secondary }),
        )
        .child(
          text(address.clone())
            .key(format!("mcp-{name}/address"))
            .font(typography::MONO_SM)
            .color(p.ink_secondary)
            .w_full()
            .truncate_fade()
            .help(address),
        ),
    )
    .child(toggle.mr(space::SPACE_1))
    .child(edit)
    .child(remove)
}
