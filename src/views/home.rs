use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;

#[component]
fn GlowButton(href: String, target: Option<String>, platform: String, value: String) -> Element {
    let mut mouse_pos = use_signal(|| (50.0, 50.0));
    let mut is_hovering = use_signal(|| false);

    let (x, y) = mouse_pos();
    let glow_style = format!(
        "background: radial-gradient(circle at {}% {}%, rgba(168, 85, 247, 0.5) 0%, rgba(139, 92, 246, 0.3) 30%, rgba(139, 92, 246, 0.1) 50%, transparent 70%);",
        x, y
    );
    let opacity = if is_hovering() { "1" } else { "0" };

    rsx! {
        a {
            href: "{href}",
            target: target.unwrap_or_default(),
            class: "relative px-6 py-3 rounded-full border border-purple-400/20 overflow-hidden transition-all duration-300 ease-out hover:border-purple-400/50 bg-purple-500/10",
            onmouseenter: move |_| {
                is_hovering.set(true);
            },
            onmouseleave: move |_| {
                is_hovering.set(false);
            },
            onmousemove: move |e| {
                let rect = e.data().element_coordinates();
                let target_width = 200.0;
                let target_height = 48.0;
                let x = (rect.x / target_width * 100.0).clamp(0.0, 100.0);
                let y = (rect.y / target_height * 100.0).clamp(0.0, 100.0);
                mouse_pos.set((x, y));
            },
            div {
                class: "absolute inset-0 rounded-full transition-opacity duration-300 ease-out pointer-events-none",
                style: "{glow_style} opacity: {opacity};",
            }
            span { class: "relative z-10 text-purple-300/90", "{platform} " }
            span { class: "relative z-10 font-medium text-white", "{value}" }
        }
    }
}

#[component]
pub fn Home() -> Element {
    let mut timestamp = use_signal(|| get_timestamp());

    use_future(move || async move {
        loop {
            TimeoutFuture::new(100).await;
            timestamp.set(get_timestamp());
        }
    });

    rsx! {
        div {
            class: "min-h-screen bg-black text-white relative overflow-hidden",

            div { class: "absolute top-0 left-0 w-[700px] h-[700px] bg-purple-600/20 rounded-full blur-[200px]" }
            div { class: "absolute bottom-0 right-0 w-[500px] h-[500px] bg-violet-500/15 rounded-full blur-[180px]" }
            div { class: "absolute top-1/2 right-1/4 w-[300px] h-[300px] bg-fuchsia-600/10 rounded-full blur-[150px]" }

            div {
                class: "absolute inset-0 flex items-center justify-center",
                div {
                    class: "text-left",
                    h1 {
                        class: "text-5xl sm:text-6xl md:text-7xl lg:text-8xl font-bold leading-tight tracking-tight",
                        "There's "
                        span {
                            class: "text-transparent bg-clip-text bg-gradient-to-r from-purple-400 via-violet-400 to-fuchsia-400",
                            "nothing"
                        }
                        "."
                    }
                    div {
                        class: "mt-8 space-y-1",
                        p {
                            class: "text-neutral-300",
                            "Caipira"
                        }
                        p {
                            class: "text-neutral-500 text-sm font-mono",
                            "@caipira113"
                        }
                    }
                    div {
                        class: "mt-4 font-mono text-xs text-purple-300/40",
                        "{timestamp}"
                    }
                }
            }

            div {
                class: "absolute bottom-10 left-0 right-0 flex justify-center",
                div {
                    class: "flex items-center gap-3 px-4 py-3 rounded-2xl bg-white/5 border border-white/10 backdrop-blur-xl",

                    GlowButton {
                        href: "https://github.com/caipira113".to_string(),
                        target: Some("_blank".to_string()),
                        platform: "GitHub".to_string(),
                        value: "caipira113".to_string(),
                    }

                    GlowButton {
                        href: "https://stella.place/@caipira113".to_string(),
                        target: Some("_blank".to_string()),
                        platform: "Fediverse".to_string(),
                        value: "@caipira113@stella.place".to_string(),
                    }

                    GlowButton {
                        href: "mailto:caipira@libnare.net".to_string(),
                        target: None,
                        platform: "Email".to_string(),
                        value: "caipira@libnare.net".to_string(),
                    }
                }
            }
        }
    }
}

fn get_timestamp() -> String {
    let now = js_sys::Date::now();
    let timestamp = now / 1000.0;
    format!("{:.16}", timestamp)
}
