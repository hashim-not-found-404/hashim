use std::str::FromStr;
use use_case_create_company_client::Intent;
use use_case_prelude_ui::*;

const CURRENCIES: [&str; 2] = ["USD", "IQD"];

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
        Layers {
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

            Stack { gap: Size::Lg,
                // the name gets three shares, the currency one.
                // Both fill their line when they wrap alone.
                Row { gap: Size::Lg, align: Align::Start,
                    Item { share: Share::Three, min: Size::Md,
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

                    Item { share: Share::One, min: Size::Sm,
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

                Row { justify: Justify::End,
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
}
