use dioxus::prelude::*;

fn main() {
    dioxus_tui::launch(app);
}

fn app(cx: Scope) -> Element {
    let input_text = use_state(cx, String::new);
    let label_text = use_state(cx, || String::from("No text yet"));

    cx.render(rsx! {
        div {
            width: "100%",
            height: "100%",
            flex_direction: "column",
            padding: "2",

            div {
                margin_bottom: "1",
                "Input Box:"
            }

            input {
                oninput: move |evt| {
                    input_text.set(evt.value.clone());
                },
                margin_bottom: "2",
            }

            button {
                onclick: move |_| {
                    label_text.set(input_text.get().clone());
                },
                margin_bottom: "2",
                border_style: "solid",
                color: "green",
                "[ Submit ]"
            }

            div {
                margin_bottom: "1",
                "Label:"
            }

            div {
                "{label_text.get()}"
            }
        }
    })
}
