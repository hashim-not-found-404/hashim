use use_case_create_journal_client::Intent;
use use_case_prelude_ui::*;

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
                operation_name: "create journal",
                show_dialog,
            }

            Stack { gap: Size::Lg,

                Row { align: Align::Start,
                    Item { share: Share::One, min: Size::Md,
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
                    p { "resolved company: {uuid}" }
                }

                Row { align: Align::Start,
                    Item { share: Share::One, min: Size::Md,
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
                    }
                }

                CheckBox {
                    label: "Track quantity",
                    value: is_it_contain_quantity,
                    disabled: is_loading,
                    onclick: move |_| {
                        sender(Intent::IsItContainQuantity(!is_it_contain_quantity));
                    },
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
