use std::str::FromStr;
use use_case_create_company_client::Intent;
use use_case_prelude_ui::*;

const CURRENCIES: [&str; 2] = ["USD", "IQD"];

const ROOT: &str = "
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
    position: relative;
    min-height: inherit;
";

const FIELDS: &str = "
    align-items: flex-start;
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-5);
    width: 100%;
";

const NAME_SLOT: &str = "
    flex: 1 1 220px;
    min-width: 0;
";

const CURRENCY_SLOT: &str = "
    flex: 0 0 160px;
    min-width: 0;
";

const ACTIONS: &str = "
    display: flex;
    justify-content: flex-end;
    margin-top: auto;
";

#[component]
pub fn Component(
    sender: EventHandler<Intent>,
    show_dialog: Dialog,
    is_loading: bool,
    company_name: String,
    currency: Currency,
    company_name_error: Option<String>,
) -> Element {
    let name_error = match company_name_error {
        Some(message) => WarningAndError::Error(message),
        None => WarningAndError::None,
    };

    let currency_names: Vec<String> = CURRENCIES.iter().map(|c| c.to_string()).collect();

    rsx! {
        div { style: ROOT,
            DialogComponent {
                dont_wait_for_server_response: move || {
                    sender(Intent::Consent(UserConsent::DontWaitForServerResponse));
                },
                wait_for_server_response: move || {
                    sender(Intent::Consent(UserConsent::WaitForServerResponse));
                },
                cancel_operation: move || {
                    sender(Intent::Consent(UserConsent::CancelOperation));
                },
                operation_name: "create company",
                show_dialog,
            }

            div { style: FIELDS,
                div { style: NAME_SLOT,
                    InputField {
                        label: "Company name",
                        placeholder: "e.g. Acme Trading",
                        value: company_name,
                        disabled: is_loading,
                        error: name_error,
                        oninput: move |event: FormEvent| {
                            sender(Intent::CompanyName(event.value()));
                        },
                    }
                }

                div { style: CURRENCY_SLOT,
                    ComboBox {
                        label: "Currency",
                        value: Some(currency.as_str().to_string()),
                        list: currency_names,
                        disabled: is_loading,
                        onselect: move |i: usize| {
                            let picked = CURRENCIES
                                .get(i)
                                .and_then(|c| Currency::from_str(c).ok())
                                .unwrap_or_default();
                            sender(Intent::Currency(picked));
                        },
                    }
                }
            }

            div { style: ACTIONS,
                PrimaryButton {
                    label: "submit",
                    disabled: is_loading,
                    onclick: move |_| {
                        sender(Intent::Submit);
                    },
                }
            }
        }
    }
}
