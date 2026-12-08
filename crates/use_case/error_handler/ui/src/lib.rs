use use_case_error_handler_client::ErrorList;
use use_case_error_handler_client::Intent;
use use_case_prelude_ui::*;

const TRIGGER_WRAP: &str = "
    bottom: var(--space-5);
    position: fixed;
    right: var(--space-5);
    z-index: 60;
";

const OVERLAY: &str = "
    -webkit-backdrop-filter: blur(6px);
    backdrop-filter: blur(6px);
    align-items: center;
    background: var(--scrim);
    display: flex;
    inset: 0;
    justify-content: center;
    padding: var(--space-5);
    position: fixed;
    z-index: 55;
";

const CARD_WRAP: &str = "
    display: flex;
    flex-direction: column;
    max-height: 80vh;
    max-width: 640px;
    width: 100%;
";

const HEADER: &str = "
    align-items: center;
    border-bottom: 1px solid var(--line);
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    justify-content: space-between;
    padding-bottom: var(--space-4);
";

const TITLE: &str = "
    color: var(--brand);
    font-size: var(--font-size-1);
    font-weight: bold;
    letter-spacing: 0.08em;
    margin: 0;
    text-transform: uppercase;
";

const HEADER_ACTIONS: &str = "
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
";

const LIST: &str = "
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-height: 0;
    overflow-y: auto;
    padding-top: var(--space-4);
";

const ROW: &str = "
    border: 1px solid var(--line);
    border-radius: var(--radius);
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-4);
";

const ROW_HEAD: &str = "
    align-items: center;
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-3);
    justify-content: space-between;
";

const ROW_META: &str = "
    align-items: center;
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    min-width: 0;
";

const COUNT: &str = "
    background: var(--hover);
    border: 1px solid var(--line-strong);
    border-radius: 999px;
    color: var(--brand);
    font-size: var(--font-size-2);
    padding: 0 var(--space-2);
";

const NAME: &str = "
    color: var(--brand);
    font-size: var(--font-size-1);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
";

const TIME: &str = "
    color: var(--brand);
    font-size: var(--font-size-2);
    opacity: 0.55;
";

const ROW_ACTIONS: &str = "
    display: flex;
    gap: var(--space-2);
";

const BACKTRACE: &str = "
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    color: var(--brand);
    font-family: var(--font-family-1);
    font-size: var(--font-size-2);
    line-height: 1.5;
    margin: 0;
    max-height: 240px;
    overflow: auto;
    padding: var(--space-3);
    white-space: pre-wrap;
    word-break: break-word;
";

#[component]
pub fn Component(sender: EventHandler<Intent>, is_expand_all: bool, errors: ErrorList) -> Element {
    if errors.0.is_empty() {
        return rsx!();
    }

    let count = errors.0.len();

    if !is_expand_all {
        return rsx! {
            div { style: TRIGGER_WRAP,
                TertiaryButton {
                    label: "⚠ {count} errors",
                    onclick: move |_| sender(Intent::ExpandOrCollapseAll),
                }
            }
        };
    }

    rsx! {
        div { style: TRIGGER_WRAP,
            TertiaryButton {
                label: "⚠ {count} errors",
                onclick: move |_| sender(Intent::ExpandOrCollapseAll),
            }
        }

        div {
            style: OVERLAY,
            onclick: move |_| sender(Intent::ExpandOrCollapseAll),

            div {
                style: CARD_WRAP,
                onclick: move |e: MouseEvent| e.stop_propagation(),

                Card {
                    div { style: HEADER,
                        h2 { style: TITLE, "Errors ({count})" }

                        div { style: HEADER_ACTIONS,
                            SecondaryButton {
                                label: "Collapse all",
                                onclick: move |_| sender(Intent::ExpandOrCollapseAll),
                            }
                            TertiaryButton {
                                label: "Delete all",
                                onclick: move |_| sender(Intent::DeleteAll),
                            }
                        }
                    }

                    div { style: LIST,
                        for (index, error) in errors.0.iter().enumerate() {
                            {
                                let name = error.name.clone();
                                let occurrences = error.number_of_errors;
                                let time = format_unix_ms(error.time_unix_ms);
                                let back_trace = error.back_trace.clone();
                                let is_error_expanded = error.is_expand;

                                rsx! {
                                    div { style: ROW,
                                        div { style: ROW_HEAD,
                                            div { style: ROW_META,
                                                span { style: COUNT, "×{occurrences}" }
                                                span { style: NAME, "{name}" }
                                            }
                                            span { style: TIME, "{time}" }
                                        }

                                        div { style: ROW_ACTIONS,
                                            SecondaryButton {
                                                label: if is_error_expanded { "Hide" } else { "Show" },
                                                onclick: move |_| sender(Intent::ExpandOrCollapseOne(index)),
                                            }
                                            TertiaryButton {
                                                label: "Delete",
                                                onclick: move |_| sender(Intent::DeleteOne(index)),
                                            }
                                        }

                                        if is_error_expanded {
                                            if let Some(bt) = back_trace {
                                                pre { style: BACKTRACE, "{bt}" }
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
    }
}

fn format_unix_ms(ms: u64) -> String {
    DateTime::from_timestamp_millis(ms as i64)
        .unwrap_or_default()
        .format("%Y-%m-%d %H:%M:%S UTC")
        .to_string()
}
