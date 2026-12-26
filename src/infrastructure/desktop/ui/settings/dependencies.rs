use super::*;

impl Settings {
    pub(super) fn dependencies(&self, cx: &gpui::App) -> DependencySettings {
        DependencySettings {
            automatic: self.automatic,
            paths: TOOLS.map(|(key, _)| self.value(key, cx).trim().to_owned()),
        }
    }
}

impl Editor {
    pub(in crate::desktop::ui) fn dependency_warning(
        &self,
        cx: &Context<Self>,
    ) -> Option<gpui::AnyElement> {
        let names = self.dependency_notice.as_ref()?;
        Some(
            div()
                .absolute()
                .top(px(48.))
                .right(px(16.))
                .bg(rgb(SURFACE))
                .border_1()
                .border_color(rgb(0xb68b52))
                .rounded_sm()
                .shadow_md()
                .flex()
                .items_center()
                .gap_3()
                .p_3()
                .text_xs()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .child(
                            div()
                                .text_color(rgb(0xf3c477))
                                .child("Missing external tools"),
                        )
                        .child(names.clone()),
                )
                .child(
                    button("review-dependencies", "Open Dependencies")
                        .debug_selector(|| "review-dependencies".into())
                        .bg(rgb(ELEVATED))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_settings(window, cx);
                            if let Some(s) = &mut this.settings {
                                s.tab = 3;
                            }
                            this.dependency_notice = None;
                            cx.notify();
                        })),
                )
                .child(
                    self.icon("dismiss-dependencies", Icon::Close, "Dismiss", false)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.dependency_notice = None;
                            cx.notify();
                        })),
                )
                .into_any_element(),
        )
    }

    fn check_tools(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.settings.as_ref() else {
            return;
        };
        let draft = s.dependencies(cx);
        let report = self.session().check_dependencies(&draft);
        if let Some(s) = &mut self.settings {
            s.checked = report.map(|r| (draft, r));
            s.error.clear();
        }
        cx.notify();
    }

    fn browse_tool(&mut self, key: &'static str, cx: &mut Context<Self>) {
        let field = self.settings.as_ref().unwrap().fields[key].clone();
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Choose executable".into()),
        });
        cx.spawn(async move |entity, cx| {
            let result = paths.await;
            let _ = entity.update(cx, |this, cx| {
                let Some(s) = &mut this.settings else { return };
                if s.fields[key] != field {
                    return;
                }
                match result {
                    Ok(Ok(Some(paths))) => {
                        if let Some(file) = paths.first() {
                            field.update(cx, |f, cx| f.set_text(&file.to_string_lossy(), cx));
                            this.check_tools(cx);
                        }
                    }
                    Ok(Ok(None)) => (),
                    Ok(Err(e)) => s.error = e.to_string(),
                    Err(e) => s.error = e.to_string(),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn dependency_form(&self, cx: &Context<Self>) -> gpui::AnyElement {
        let s = self.settings.as_ref().unwrap();
        let draft = s.dependencies(cx);
        let auto = s.automatic;
        let header = div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .text_lg()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Dependencies"),
            )
            .child(
                button(
                    "tool-auto",
                    if auto {
                        "Auto-detect  On"
                    } else {
                        "Auto-detect  Off"
                    },
                )
                .debug_selector(|| "tool-auto".into())
                .when(auto, |e| e.text_color(rgb(ACCENT)).bg(rgb(ELEVATED)))
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(s) = &mut this.settings {
                        s.automatic = !s.automatic;
                    }
                    this.check_tools(cx)
                })),
            )
            .child(
                button("check-tools", "Check paths")
                    .debug_selector(|| "check-tools".into())
                    .on_click(cx.listener(|this, _, _, cx| this.check_tools(cx))),
            );
        let mut form=div().text_xs().child(header)
            .child(div().mt_2().text_color(rgb(MUTED)).child("Enter a binary or folder path. Clear it to use automatic detection, or PATH only when off."))
            .child(div().mt_1().mb_2().text_color(rgb(ACCENT)).child("Apply changes and restart VJAY to use new paths."));
        for (i, (key, name)) in TOOLS.into_iter().enumerate() {
            let checked = s
                .checked
                .as_ref()
                .filter(|(prev, _)| prev.automatic == auto && prev.paths[i] == draft.paths[i])
                .map(|(_, r)| &r[i]);
            let (status, color) = match checked {
                None => ("Unchecked", MUTED),
                Some(t) if !t.found => ("Missing", 0xefad77),
                Some(t) if t.from_cli => ("CLI override", ACCENT),
                Some(_) => ("Found", VALUE),
            };
            let detail = checked
                .filter(|t| t.found)
                .map(|t| {
                    t.candidates()
                        .map(|p| p.display().to_string())
                        .collect::<Vec<_>>()
                        .join(" · ")
                })
                .unwrap_or_else(|| match i {
                    0 => "Media decoding and merging".into(),
                    1 => "Media metadata".into(),
                    2 => "URL imports".into(),
                    _ => "YouTube JavaScript runtime".into(),
                });
            form = form.child(
                div()
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .py_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .w(px(106.))
                                    .flex_shrink_0()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(name),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .child(s.fields[key].clone()),
                            )
                            .child(
                                button(SharedString::from(format!("browse-{key}")), "Browse…")
                                    .debug_selector(move || format!("browse-{key}"))
                                    .on_click(
                                        cx.listener(move |this, _, _, cx| {
                                            this.browse_tool(key, cx)
                                        }),
                                    ),
                            )
                            .child(
                                self.icon(
                                    format!("clear-{key}"),
                                    Icon::Reset,
                                    "Clear override",
                                    false,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        if let Some(s) = &this.settings {
                                            s.fields[key].update(cx, |f, cx| f.set_text("", cx));
                                        }
                                        this.check_tools(cx);
                                    },
                                )),
                            ),
                    )
                    .child(
                        div()
                            .mt_1()
                            .flex()
                            .gap_2()
                            .child(
                                div()
                                    .w(px(106.))
                                    .flex_shrink_0()
                                    .text_color(rgb(color))
                                    .child(status),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .text_color(rgb(MUTED))
                                    .truncate()
                                    .child(detail),
                            ),
                    ),
            );
        }
        form.child(install_guide()).into_any_element()
    }
}

fn install_guide() -> Div {
    let mut guide = div()
        .border_t_1()
        .border_color(rgb(BORDER))
        .pt_3()
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .child("Install guide"),
        )
        .child(div().mt_1().text_color(rgb(MUTED)).child(
            "FFmpeg includes ffprobe. For YouTube, add yt-dlp and Deno 2.3+ or Node.js 22+.",
        ));
    for (label, command) in [
        ("Windows · PowerShell", "winget install -e --id Gyan.FFmpeg"),
        ("", "winget install -e --id yt-dlp.yt-dlp"),
        ("", "winget install -e --id DenoLand.Deno"),
        ("macOS · Terminal", "brew install ffmpeg yt-dlp deno"),
    ] {
        if !label.is_empty() {
            guide = guide.child(div().mt_2().mb_1().text_color(rgb(ACCENT)).child(label));
        }
        guide = guide.child(
            div()
                .flex()
                .items_center()
                .bg(rgb(BACKGROUND))
                .px_2()
                .child(div().flex_1().child(command))
                .child(
                    button(SharedString::from(format!("copy-{command}")), "Copy").on_click(
                        move |_, _, cx| {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(command.into()))
                        },
                    ),
                ),
        );
    }
    guide.child(div().mt_2().text_color(rgb(MUTED)).child("Restart VJAY and check paths. In Internal Browser, paste a video URL and connect Image to Output."))
}
