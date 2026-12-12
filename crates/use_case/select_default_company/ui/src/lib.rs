use use_case_prelude_ui::*;
use use_case_select_default_company_client::Intent;

#[component]
pub fn Component(
    sender: EventHandler<Intent>,
    user_name: String,
    is_loading: bool,
    companies: Vec<(CompanyUuid, String)>,
    branches: Vec<(BranchUuid, String)>,
    selected_company: Option<CompanyUuid>,
    selected_company_name: Option<String>,
    selected_branch: Option<BranchUuid>,
    selected_branch_name: Option<String>,
) -> Element {
    use_effect(move || {
        sender(Intent::Subscribe);
    });

    use_drop(move || {
        sender(Intent::UnSubscribe);
    });

    let company_names: Vec<String> = companies.iter().map(|(_, name)| name.clone()).collect();
    let company_uuids: Vec<CompanyUuid> = companies.iter().map(|(uuid, _)| uuid.clone()).collect();
    let branch_names: Vec<String> = branches.iter().map(|(_, name)| name.clone()).collect();
    let branch_uuids: Vec<BranchUuid> = branches.iter().map(|(uuid, _)| uuid.clone()).collect();

    let has_company = selected_company.is_some();

    let status = if is_loading {
        Some("loading…")
    } else if companies.is_empty() {
        Some("no companies")
    } else if has_company && branches.is_empty() {
        Some("no branches for this company")
    } else {
        None
    };

    let company_uuids_for_select = company_uuids.clone();
    let branch_uuids_for_select = branch_uuids.clone();

    rsx! {
        CardLook {
            Card {
                div { style: "
                    display: flex;
                    flex-direction: column;
                    gap: 12px;
                    width: 100%;
                ",

                    // the row: USER / company / branch
                    div { style: "
                        align-items: center;
                        display: flex;
                        flex-wrap: wrap;
                        gap: 12px;
                    ",

                        span { style: "
                            color: var(--brand);
                            font-size: var(--font-size-1);
                            font-weight: bold;
                            letter-spacing: 0.05em;
                        ",
                            "{user_name}"
                        }

                        div { style: "
                            flex: 1 1 180px;
                            min-width: 0;
                        ",
                            ComboBox {
                                label: "Company",
                                value: selected_company_name,
                                list: company_names,
                                disabled: is_loading,
                                onselect: move |index: usize| {
                                    if let Some(uuid) = company_uuids_for_select.get(index) {
                                        sender(Intent::SelectCompany(uuid.clone()));
                                    }
                                },
                            }
                        }

                        div { style: "
                            flex: 1 1 180px;
                            min-width: 0;
                        ",
                            ComboBox {
                                label: "Branch",
                                value: selected_branch_name,
                                list: branch_names,
                                disabled: is_loading || !has_company,
                                onselect: move |index: usize| {
                                    if let Some(uuid) = branch_uuids_for_select.get(index) {
                                        sender(Intent::SelectBranch(uuid.clone()));
                                    }
                                },
                            }
                        }
                    }

                    if let Some(text) = status {
                        p { style: "
                            color: color-mix(in srgb, var(--brand) 50%, transparent);
                            font-size: var(--font-size-2);
                            margin: 0;
                        ",
                            "{text}"
                        }
                    }
                }
            }
        }
    }
}
