use crate::model::TypeGlobalModel;
use crate::use_case_navigator::client::Intent as NavIntent;
use crate::use_case_navigator::client::Message;
use crate::use_case_navigator::client::Navigator;
use crate::utils::COMMANDER;
use crate::utils::init_commander_and_model;
use crate::utils::send;
use crate::utils::with_model;
use crate::wire::AccountForBranchForm;
use crate::wire::AccountForm;
use crate::wire::BranchForm;
use crate::wire::CompanyForm;
use crate::wire::JournalForm;
use dioxus::prelude::document;
use dioxus::prelude::*;
use std::ops::Deref;
use use_case_home_wire_client::FormEntry;
use use_case_home_wire_client::FormId;
use use_case_home_wire_client::render_to_element;
use utility_ui::hosh_hosh_ui_dioxus::style_simple::*;
use utility_ui::hosh_hosh_ui_dioxus::*;

#[derive(Debug, Clone, PartialEq, Routable)]
pub(crate) enum Route {
    #[layout(RootLayout)]
    #[route("/")]
    SignIn {},
    #[route("/sign_up")]
    SignUp {},
    #[route("/home")]
    Home {},
}

#[component]
fn RootLayout() -> Element {
    let desired_route = use_memo(move || {
        with_model(|m| {
            if m.user_uuid().is_some() {
                Route::Home {}
            } else {
                match m.navigator {
                    Navigator::SignIn => Route::SignIn {},
                    Navigator::SignUp => Route::SignUp {},
                }
            }
        })
    });

    use_effect(move || {
        navigator().push(desired_route());
    });

    rsx! {
        StyleInjector {}
        Outlet::<Route> {}
    }
}

#[component]
pub(crate) fn App() -> Element {
    init_commander_and_model();

    let (is_expand_all, errors) = with_model(|m| {
        (
            m.page_error_handler.is_expand_all.clone(),
            m.page_error_handler.errors.clone(),
        )
    });

    rsx! {
        Router::<Route> {}
        use_case_error_handler_wire_client::Component {
            sender: move |i| send(use_case_error_handler_wire_client::Message::Intent(i)),
            is_expand_all,
            errors,
        }
    }
}

const PAGE: &str = "
    display: flex;
    flex-direction: column;
    gap: 24px;
    margin: 0 auto;
    max-width: 960px;
    padding: 24px;
    width: 100%;
";

const LIST: &str = "
    display: flex;
    flex-direction: column;
    gap: 16px;
";

const CARD_HEADER: &str = "
    align-items: center;
    border-bottom: 1px solid var(--glass);
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    justify-content: space-between;
    padding-bottom: var(--space-5);
";

const ACTIONS: &str = "
    display: flex;
    gap: 8px;
";

const FORM_KINDS: [&str; 5] = [
    "Account",
    "Branch",
    "Company",
    "Account for Branch",
    "Journal",
];

#[component]
fn Home() -> Element {
    let (
        user_name,
        is_loading_companies,
        companies,
        branches,
        selected_company,
        selected_company_name,
        selected_branch,
        selected_branch_name,
        forms,
    ) = with_model(|m| {
        let page = &m.page_select_default_company;
        (
            m.user_name
                .clone()
                .or_else(|| Some(m.user_id.clone()))
                .unwrap_or_default(),
            page.async_state.clone().is_loading(),
            page.list_of_companies(),
            page.list_of_branches(
                &use_case_select_default_company_wire_client::ModelAccess::global_model(m),
            ),
            m.selected_company_uuid.clone(),
            page.selected_company_name(
                &use_case_select_default_company_wire_client::ModelAccess::global_model(m),
            ),
            m.selected_company_branch_uuid.clone(),
            page.selected_company_branch_name(
                &use_case_select_default_company_wire_client::ModelAccess::global_model(m),
            ),
            m.page_home.forms.clone(),
        )
    });

    let kind_names: Vec<String> = FORM_KINDS.iter().map(|k| k.to_string()).collect();

    rsx! {
        div { style: PAGE,

            use_case_select_default_company_wire_client::Component {
                sender: move |i| send(use_case_select_default_company_wire_client::Message::Intent(i)),
                user_name,
                is_loading: is_loading_companies,
                companies,
                branches,
                selected_company,
                selected_company_name,
                selected_branch,
                selected_branch_name,
            }

            ComboBox {
                label: "Add form",
                value: None,
                list: kind_names,
                onselect: move |i: usize| {
                    let intent = match i {
                        0 => use_case_home_wire_client::Intent::AddForm(Box::new(AccountForm::default())),
                        1 => use_case_home_wire_client::Intent::AddForm(Box::new(BranchForm::default())),
                        2 => use_case_home_wire_client::Intent::AddForm(Box::new(CompanyForm::default())),
                        3 => use_case_home_wire_client::Intent::AddForm(Box::new(AccountForBranchForm::default())),
                        4 => use_case_home_wire_client::Intent::AddForm(Box::new(JournalForm::default())),
                        _ => return,
                    };
                    send(use_case_home_wire_client::Message::Intent(intent));
                },
            }

            div { style: LIST,
                for entry in forms.iter() {
                    FormInstance { key: "{entry.id:?}", entry: entry.clone() }
                }
            }
        }
    }
}

#[component]
fn FormInstance(entry: FormEntry) -> Element {
    let form_id: FormId = entry.id;
    let form = entry.form;

    let is_loading = form.is_loading();
    let id_text = format!("{:?}", form_id.deref());

    let model_snapshot: TypeGlobalModel = with_model(|m| m.clone());
    let rendered = render_to_element(form.as_ref(), form_id, &model_snapshot, &COMMANDER);

    rsx! {
        Card {
            div { style: CARD_HEADER,
                div { style: "display: flex; align-items: center; gap: 12px;",
                    TertiaryButton {
                        label: id_text.clone(),
                        onclick: move |_| {
                            let js = format!("navigator.clipboard.writeText({:?})", id_text);
                            document::eval(&js);
                        },
                        description: "Copy Form ID",
                    }
                }

                div { style: ACTIONS,
                    SecondaryButton {
                        label: "Copy",
                        onclick: move |_| {
                            send(use_case_home_wire_client::Message::Intent(
                                use_case_home_wire_client::Intent::CopyForm(form_id),
                            ));
                        },
                    }
                    TertiaryButton {
                        label: "Delete",
                        disabled: is_loading,
                        onclick: move |_| {
                            send(use_case_home_wire_client::Message::Intent(
                                use_case_home_wire_client::Intent::DeleteForm(form_id),
                            ));
                        },
                    }
                }
            }

            {rendered}
        }
    }
}

#[component]
fn SignIn() -> Element {
    let (show_dialog, user_id, password, error_user_id, error_password, is_loading) =
        with_model(|m| {
            let page = &m.page_sign_in;
            (
                page.show_dialog.clone(),
                m.user_id.clone(),
                m.password.clone(),
                page.error_user_id()
                    .map(|e| WarningAndError::Error(format!("{e:?}")))
                    .unwrap_or(WarningAndError::None),
                page.error_password()
                    .map(|e| WarningAndError::Error(format!("{e:?}")))
                    .unwrap_or(WarningAndError::None),
                page.async_state.clone().is_loading(),
            )
        });

    rsx! {
        use_case_sign_in_wire_client::Component {
            sender: move |i| send(use_case_sign_in_wire_client::Message::Intent(i)),
            on_go_to_sign_up: move || send(Message::Intent(NavIntent::GoToSignUp)),
            show_dialog,
            user_id,
            password,
            error_user_id,
            error_password,
            is_loading,
        }
    }
}

#[component]
fn SignUp() -> Element {
    let (show_dialog, user_id, user_name, password, error_user_id, error_user_name, is_loading) =
        with_model(|m| {
            let page = &m.page_sign_up;
            (
                page.show_dialog.clone(),
                m.user_id.clone(),
                m.user_name.clone(),
                m.password.clone(),
                page.error_user_id()
                    .map(|e| WarningAndError::Error(format!("{e:?}")))
                    .unwrap_or(WarningAndError::None),
                page.error_user_name()
                    .map(|e| WarningAndError::Error(format!("{e:?}")))
                    .unwrap_or(WarningAndError::None),
                page.async_state.clone().is_loading(),
            )
        });

    rsx! {
        use_case_sign_up_wire_client::Component {
            sender: move |i| send(use_case_sign_up_wire_client::Message::Intent(i)),
            on_back: move || send(Message::Intent(NavIntent::GoToSignIn)),
            show_dialog,
            user_id,
            user_name,
            password,
            error_user_id,
            error_user_name,
            is_loading,
        }
    }
}
