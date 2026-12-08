use use_case_create_journal_client::Intent;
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
    company_name: String,
    company_name_error: Option<String>,
    resolved_company_uuid: Option<String>,
    name: String,
    name_error: Option<String>,
    is_it_contain_quantity: bool,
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

    let name_msg = match name_error {
        Some(message) => WarningAndError::Error(message),
        None => WarningAndError::None,
    };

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
                operation_name: "create journal",
                show_dialog,
            }

            div {
                style: COLUMN,
                InputFieldWithList::<2> {
                    label: "Company",
                    placeholder: "type company name or use default",
                    value: company_name,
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
                    label: "Journal name",
                    placeholder: "e.g. Cash movements",
                    value: name,
                    disabled: is_loading,
                    error: name_msg,
                    oninput: move |event: FormEvent| {
                        sender(Intent::Name(event.value()));
                    },
                }

                CheckBox {
                    label: "Track quantity",
                    value: is_it_contain_quantity,
                    disabled: is_loading,
                    onclick: move |_| {
                        sender(Intent::IsItContainQuantity(!is_it_contain_quantity));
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
