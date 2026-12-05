use crate::domain::Dialog;
use dioxus::prelude::*;
use hosh_hosh_ui_dioxus::style_simple::PrimaryButton;
use hosh_hosh_ui_dioxus::style_simple::SecondaryButton;
use hosh_hosh_ui_dioxus::style_simple::TertiaryButton;

#[component]
pub fn DialogComponent(
    dont_wait_for_server_response: EventHandler,
    wait_for_server_response: EventHandler,
    cancel_operation: EventHandler,
    operation_name: &'static str,
    show_dialog: Dialog,
) -> Element {
    match show_dialog {
        Dialog::Hide => rsx! {},
        Dialog::Show => {
            rsx! {
                div {
                    style: "
                        display: flex;
                        flex-direction: column;
                        justify-content: center;
                        align-items: stretch;
                        gap: 24px;
                        padding: 24px;
                        position: absolute;
                        inset: 0;
                        z-index: 50;
                        background: color-mix(in srgb, var(--on-brand) 70%, transparent);
                        overflow: hidden;
                    ",
                    label {
                        style: "
                            font-size: var(--font-size-1);
                            font-family: var(--font-family-1);
                        ",
                        "do you want to proceed operation {operation_name} offline"
                    }
                    PrimaryButton {
                        onclick: move |_| {
                            dont_wait_for_server_response(());
                        },
                        label: "Yes",
                    }
                    SecondaryButton {
                        onclick: move |_| {
                            wait_for_server_response(());
                        },
                        label: "No",
                    }
                    TertiaryButton {
                        onclick: move |_| {
                            cancel_operation(());
                        },
                        label: "Cancel",
                    }
                }

            }
        }
        Dialog::Error => {
            rsx! {
                div {
                    style: "
                        display: flex;
                        flex-direction: column;
                        justify-content: center;
                        align-items: stretch;
                        gap: 24px;
                        padding: 24px;
                        position: absolute;
                        inset: 0;
                        z-index: 50;
                        background: color-mix(in srgb, var(--on-brand) 70%, transparent);
                        overflow: hidden;
                    ",
                    label {
                        style: "
                            font-size: var(--font-size-1);
                            font-family: var(--font-family-1);
                        ",
                        "sorry you can't proceed now"
                    }
                }
            }
        }
    }
}

#[component]
pub fn ListInput<T: PartialEq + Clone + 'static>(
    disabled: bool,
    placeholder: String,
    selected_item: String,
    on_input: EventHandler<String>,
    on_select: EventHandler<usize>,
    list: Vec<T>,
    row_renderer: Callback<T, Element>,
) -> Element {
    let mut is_open = use_signal(|| false);

    rsx! {
        div {
            input {
                disabled,
                placeholder: "{placeholder}",
                value: selected_item,
                onfocus: move |_| is_open.set(true),
                onblur: move |_| is_open.set(false),
                oninput: move |event| {
                    let v = event.value();
                    is_open.set(true);
                    on_input.call(v);
                },
            }

            if is_open() {
                if list.is_empty() {
                    ul {
                        li { "no items" }
                    }
                } else {
                    ul {
                        for (idx, item) in list.iter().enumerate() {
                            {
                                rsx! {
                                    li {
                                        key: "{idx}",
                                        onmousedown: move |event| {
                                            event.prevent_default();
                                            is_open.set(false);
                                            on_select.call(idx);
                                        },
                                        {row_renderer.call(item.clone())}
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
