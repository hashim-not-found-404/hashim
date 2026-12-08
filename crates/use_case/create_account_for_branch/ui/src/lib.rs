use accounting_engine::accounting_stuff::InFlowType;
use accounting_engine::accounting_stuff::OutFlowType;
use use_case_create_account_for_branch_client::Intent;
use use_case_create_account_for_branch_domain::AccountUuid;
use use_case_prelude_ui::*;

const OUTFLOW_OPTIONS: [OutFlowType; 8] = [
    OutFlowType::Manual,
    OutFlowType::QuantityEqualAmount,
    OutFlowType::QuantityEqualZero,
    OutFlowType::Wac,
    OutFlowType::Fifo,
    OutFlowType::Lifo,
    OutFlowType::Hifo,
    OutFlowType::Lofo,
];

const INFLOW_OPTIONS: [InFlowType; 3] = [
    InFlowType::Manual,
    InFlowType::QuantityEqualAmount,
    InFlowType::QuantityEqualZero,
];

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

const METHODS: &str = "
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-5);
    width: 100%;
";

const METHOD_SLOT: &str = "
    flex: 1 1 200px;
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
    account_name: String,
    outflow_type: OutFlowType,
    inflow_type: InFlowType,
    list_of_account_name_and_uuid: Vec<(AccountUuid, String)>,
) -> Element {
    use_effect(move || {
        sender(Intent::Subscribe);
    });

    use_drop(move || {
        sender(Intent::UnSubscribe);
    });

    let account_rows: Vec<[String; 2]> = list_of_account_name_and_uuid
        .iter()
        .map(|(uuid, name)| [name.clone(), uuid.to_string()])
        .collect();

    let outflow_labels: Vec<String> = OUTFLOW_OPTIONS
        .iter()
        .map(|t| t.as_str().to_string())
        .collect();

    let inflow_labels: Vec<String> = INFLOW_OPTIONS
        .iter()
        .map(|t| t.as_str().to_string())
        .collect();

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
                operation_name: "create account for branch",
                show_dialog,
            }

            div { style: COLUMN,
                InputFieldWithList::<2> {
                    label: "Account",
                    placeholder: "type account name",
                    value: account_name,
                    disabled: is_loading,
                    error: WarningAndError::None,
                    list: account_rows,
                    oninput: move |event: FormEvent| {
                        sender(Intent::AccountName(event.value()));
                    },
                    onselect: move |i: usize| {
                        sender(Intent::SelectedAccount(i));
                    },
                }

                div { style: METHODS,
                    div { style: METHOD_SLOT,
                        ComboBox {
                            label: "Outflow method",
                            value: Some(outflow_type.as_str().to_string()),
                            list: outflow_labels,
                            disabled: is_loading,
                            onselect: move |i: usize| {
                                if let Some(t) = OUTFLOW_OPTIONS.get(i) {
                                    sender(Intent::OutflowType(t.clone()));
                                }
                            },
                        }
                    }

                    div { style: METHOD_SLOT,
                        ComboBox {
                            label: "Inflow method",
                            value: Some(inflow_type.as_str().to_string()),
                            list: inflow_labels,
                            disabled: is_loading,
                            onselect: move |i: usize| {
                                if let Some(t) = INFLOW_OPTIONS.get(i) {
                                    sender(Intent::InflowType(t.clone()));
                                }
                            },
                        }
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
