use use_case_create_branch_client::Intent;
use use_case_prelude_ui::*;

const ROOT: &str = "
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
    position: relative;
    min-height: inherit;
";

const ROW: &str = "
    align-items: flex-start;
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-5);
    width: 100%;
";

const WIDE_SLOT: &str = "
    flex: 1 1 220px;
    min-width: 0;
";

const COORD_SLOT: &str = "
    flex: 1 1 160px;
    min-width: 0;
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
    branch_name: String,
    location: Location,
    branch_name_error: Option<String>,
    location_error: Option<String>,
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

    let branch_error = match branch_name_error {
        Some(message) => WarningAndError::Error(message),
        None => WarningAndError::None,
    };

    let location_msg = match location_error {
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
                operation_name: "create branch",
                show_dialog,
            }

            div { style: ROW,
                div { style: WIDE_SLOT,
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
                }
            }

            if let Some(uuid) = resolved_company_uuid {
                p { style: RESOLVED, "resolved company: {uuid}" }
            }

            div { style: ROW,
                div { style: WIDE_SLOT,
                    InputField {
                        label: "Branch name",
                        placeholder: "e.g. Main Street",
                        value: branch_name,
                        disabled: is_loading,
                        error: branch_error,
                        oninput: move |event: FormEvent| {
                            sender(Intent::BranchName(event.value()));
                        },
                    }
                }
            }

            div { style: ROW,
                div { style: COORD_SLOT,
                    InputField {
                        label: "Latitude",
                        placeholder: "e.g. 33.3152",
                        value: format!("{}", location.latitude),
                        disabled: is_loading,
                        error: location_msg,
                        oninput: move |event: FormEvent| {
                            sender(Intent::Latitude(event.value().parse().unwrap_or_default()));
                        },
                    }
                }

                div { style: COORD_SLOT,
                    InputField {
                        label: "Longitude",
                        placeholder: "e.g. 44.3661",
                        value: format!("{}", location.longitude),
                        disabled: is_loading,
                        error: WarningAndError::None,
                        oninput: move |event: FormEvent| {
                            sender(Intent::Longitude(event.value().parse().unwrap_or_default()));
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
