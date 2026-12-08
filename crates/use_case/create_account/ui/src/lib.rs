use use_case_create_account_client::Intent;
use use_case_prelude_ui::*;

const ROOT: &str = "
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
    position: relative;
    min-height: inherit;
";

const COLUMN: &str = "
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-5);
    width: 100%;
";

const FLAGS: &str = "
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-5);
";

const RESOLVED: &str = "
    color: var(--brand);
    font-size: var(--font-size-2);
    margin: 0;
    opacity: 0.6;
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
    is_debit: bool,
    is_permanent_account: bool,
    account_name: String,
    unit_of_measurement_of_quantity: String,
    account_name_error: Option<String>,
    company_name_error: Option<String>,
    selected_company_name: String,
    resolved_company_uuid: Option<String>,
    list_of_company_name_and_uuid: Vec<(CompanyUuid, String)>,
) -> Element {
    use_effect(move || {
        sender(Intent::Subscribe);
    });

    use_drop(move || {
        sender(Intent::UnSubscribe);
    });

    let company_rows: Vec<[String; 2]> = list_of_company_name_and_uuid
        .iter()
        .map(|(uuid, name)| [name.clone(), uuid.to_string()])
        .collect();

    let company_error = match company_name_error {
        Some(message) => WarningAndError::Error(message),
        None => WarningAndError::None,
    };

    let account_msg = match account_name_error {
        Some(message) => WarningAndError::Error(message),
        None => WarningAndError::None,
    };

    rsx! {
        h1 { "this form under construction" }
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
                operation_name: "create account",
                show_dialog,
            }

            div { style: COLUMN,
                InputFieldWithList::<2> {
                    label: "Company",
                    placeholder: "type company name or use default",
                    value: selected_company_name,
                    disabled: is_loading,
                    error: company_error,
                    list: company_rows,
                    oninput: move |event: FormEvent| {
                        sender(Intent::CompanyName(event.value()));
                    },
                    onselect: move |i: usize| {
                        sender(Intent::SelectedCompany(i));
                    },
                }

                if let Some(uuid) = resolved_company_uuid {
                    p { style: RESOLVED, "resolved company: {uuid}" }
                }

                InputField {
                    label: "Account name",
                    placeholder: "e.g. Cash on hand",
                    value: account_name,
                    disabled: is_loading,
                    error: account_msg,
                    oninput: move |event: FormEvent| {
                        sender(Intent::AccountName(event.value()));
                    },
                }

                div { style: FLAGS,
                    CheckBox {
                        label: "Is debit",
                        value: is_debit,
                        disabled: is_loading,
                        onclick: move |_| {
                            sender(Intent::IsDebit(!is_debit));
                        },
                    }
                }

                InputField {
                    label: "Unit of measurement",
                    placeholder: "e.g. kg, pcs",
                    value: unit_of_measurement_of_quantity,
                    disabled: is_loading,
                    error: WarningAndError::None,
                    oninput: move |event: FormEvent| {
                        sender(Intent::UnitOfMeasurementOfQuantity(event.value()));
                    },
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
