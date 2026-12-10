use crate::domain::Dialog;
use dioxus::prelude::*;
use hosh_hosh_ui_dioxus::style_simple::Overlay;
use hosh_hosh_ui_dioxus::style_simple::PrimaryButton;
use hosh_hosh_ui_dioxus::style_simple::SecondaryButton;
use hosh_hosh_ui_dioxus::style_simple::TertiaryButton;

const STYLES: Asset = asset!("./style.css");

#[component]
pub fn AccountingStyle() -> Element {
    rsx! {
        Stylesheet { href: STYLES }
    }
}

const DIALOG_PANEL: &str = "
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: stretch;
    gap: var(--space-5);
    text-align: center;
    height: var(--dialog-height);
    width: var(--dialog-width);
";

const DIALOG_MESSAGE: &str = "
    color: var(--brand);
    font-family: var(--font-family-1);
    font-size: var(--font-size-1);
    line-height: 1.4;
    margin: 0;
";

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
        Dialog::Show => rsx! {
            Overlay {
                div {
                    style:"
                        display: flex;
                        flex-direction: column;
                        justify-content: center;
                        align-items: center;
                        height: 100%;
                        width: 100%;
                    ",
                    div { style: DIALOG_PANEL,
                        label { style: DIALOG_MESSAGE,
                            "do you want to proceed operation {operation_name} offline"
                        }
                        PrimaryButton {
                            onclick: move |_| dont_wait_for_server_response(()),
                            label: "Yes",
                        }
                        SecondaryButton {
                            onclick: move |_| wait_for_server_response(()),
                            label: "No",
                        }
                        TertiaryButton {
                            onclick: move |_| cancel_operation(()),
                            label: "Cancel",
                        }
                    }
                }
            }
        },
        Dialog::Error => rsx! {
            Overlay {
                div {
                    style:"
                        display: flex;
                        flex-direction: column;
                        justify-content: center;
                        align-items: center;
                        height: 100%;
                        width: 100%;
                    ",
                    div { style: DIALOG_PANEL,
                        label { style: DIALOG_MESSAGE, "sorry you can't proceed now" }
                    }
                }
            }
        },
    }
}
