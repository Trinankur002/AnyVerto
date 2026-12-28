use gpui::{
    App, Bounds, Context, PathPromptOptions, Render, SharedString, Window, WindowBounds,
    WindowOptions, div, prelude::*, px, rgb, size,
};

struct PocView {
    clicks: u32,
    picked: SharedString,
}

impl Render for PocView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks;
        let picked = self.picked.clone();

        div()
            .flex()
            .flex_col()
            .size_full()
            .items_center()
            .justify_center()
            .gap_4()
            .bg(rgb(0x181a20))
            .text_color(rgb(0xe8eaed))
            .child(div().text_xl().child("Anyvert — GPUI 0.3.0 PoC"))
            .child(div().text_sm().text_color(rgb(0x9aa0a6)).child(format!("Button clicks: {clicks}")))
            .child(div().text_sm().text_color(rgb(0x8ab4f8)).child(format!("Picked path: {picked}")))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_3()
                    .child(
                        div()
                            .id("btn-click")
                            .px_4()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(0x3b82f6))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.clicks += 1;
                                cx.notify();
                            }))
                            .child("Click me"),
                    )
                    .child(
                        div()
                            .id("btn-pick")
                            .px_4()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(0x10b981))
                            .cursor_pointer()
                            .on_click(cx.listener(|_this, _, _, cx| {
                                let rx = cx.prompt_for_paths(PathPromptOptions {
                                    files: true,
                                    directories: false,
                                    multiple: true,
                                    prompt: Some("Select files for Anyvert PoC".into()),
                                });
                                cx.spawn(async move |this, cx| {
                                    if let Ok(Ok(Some(paths))) = rx.await {
                                        let label = if paths.is_empty() {
                                            "None".to_string()
                                        } else {
                                            format!("{} file(s) selected", paths.len())
                                        };
                                        let _ = this.update(cx, |view, cx| {
                                            view.picked = label.into();
                                            cx.notify();
                                        });
                                    }
                                })
                                .detach();
                            }))
                            .child("Open File Picker"),
                    ),
            )
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(560.0), px(340.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|_| PocView {
                    clicks: 0,
                    picked: "None".into(),
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
