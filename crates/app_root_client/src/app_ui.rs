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
use utility_ui::components::AccountingStyle;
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
        LayoutInjector {}
        StyleInjector {}
        AccountingStyle {}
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
        Page {
            Router::<Route> {}
            use_case_error_handler_wire_client::Component {
                sender: move |i| send(use_case_error_handler_wire_client::Message::Intent(i)),
                is_expand_all,
                errors,
            }
        }
    }
}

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

    let mut add_open = use_signal(|| false);

    const PICKER_CSS: &str = r#"
        .new-form-item {
            background: transparent;
            border: 1px solid transparent;
            border-radius: var(--radius);
            color: var(--brand);
            cursor: pointer;
            display: block;
            font: inherit;
            font-size: var(--font-size-1);
            outline: none;
            padding: var(--space-3) var(--space-4);
            text-align: left;
            transition:
                background-color var(--dur-normal) ease,
                border-color var(--dur-normal) ease,
                color var(--dur-normal) ease,
                transform var(--dur-normal) ease;
            width: 100%;
        }

        /* hover: a soft tint and a small slide to the right */
        .new-form-item:hover {
            background: var(--hover);
            border-color: var(--line);
            transform: translateX(var(--space-1));
        }

        /* keyboard focus: a visible ring, drawn inside the item */
        .new-form-item:focus-visible {
            outline: 2px solid var(--brand);
            outline-offset: -2px;
        }

        /* pressed: filled with the brand color, like the secondary button */
        .new-form-item:active {
            background: var(--brand);
            border-color: var(--brand);
            color: var(--on-brand);
            transform: translateX(var(--space-1)) scale(0.97);
        }

        @media (prefers-reduced-motion: reduce) {
            .new-form-item {
                transition: none;
            }
        }
    "#;

    rsx! {
        div { style: "
                display: flex;
                flex-direction: column;
                gap: var(--space-5);
                margin: 0 auto;
                max-width: 960px;
                padding: var(--space-5);
                width: 100%;
            ",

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

            div { style: "
                    display: flex;
                    flex-direction: column;
                    gap: var(--space-5);
                ",
                for entry in forms.iter() {
                    FormInstance { key: "{entry.id:?}", entry: entry.clone() }
                }
            }
        }

        // floating button, fixed to the bottom left of the window
        div { style: "
                bottom: var(--space-5);
                left: var(--space-5);
                position: fixed;
                z-index: 30;
            ",
            PrimaryButton { label: "+ Add form", onclick: move |_| add_open.set(true) }
        }

        if add_open() {
            style { {PICKER_CSS} }

            Overlay { onclick: move |_| add_open.set(false),

                div { style: "
                        display: flex;
                        align-items: center;
                        justify-content: center;
                        height: 100%;
                        width: 100%;
                    ",

                    CardLook {
                        Card {
                            span { style: "
                                color: var(--brand);
                                display: block;
                                font-size: var(--font-size-2);
                                letter-spacing: 0.08em;
                                margin-bottom: var(--space-2);
                                opacity: 0.55;
                                text-transform: uppercase;
                            ",
                                "New form"
                            }

                            div {
                                role: "dialog",
                                "aria-label": "Add form",
                                style: "
                                display: flex;
                                flex-direction: column;
                                gap: var(--space-1);
                            ",

                                for (index, kind) in FORM_KINDS.iter().enumerate() {
                                    button {
                                        class: "new-form-item",
                                        onclick: move |_| {
                                            let intent = match index {
                                                0 => {
                                                    use_case_home_wire_client::Intent::AddForm(
                                                        Box::new(AccountForm::default()),
                                                    )
                                                }
                                                1 => {
                                                    use_case_home_wire_client::Intent::AddForm(
                                                        Box::new(BranchForm::default()),
                                                    )
                                                }
                                                2 => {
                                                    use_case_home_wire_client::Intent::AddForm(
                                                        Box::new(CompanyForm::default()),
                                                    )
                                                }
                                                3 => {
                                                    use_case_home_wire_client::Intent::AddForm(
                                                        Box::new(AccountForBranchForm::default()),
                                                    )
                                                }
                                                4 => {
                                                    use_case_home_wire_client::Intent::AddForm(
                                                        Box::new(JournalForm::default()),
                                                    )
                                                }
                                                _ => return,
                                            };
                                            send(use_case_home_wire_client::Message::Intent(intent));
                                            add_open.set(false);
                                        },
                                        "{kind}"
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

#[component]
fn FormInstance(entry: FormEntry) -> Element {
    let form_id: FormId = entry.id;
    let form = entry.form;

    let is_loading = form.is_loading();
    let id_text = format!("{:?}", form_id.deref());

    let model_snapshot: TypeGlobalModel = with_model(|m| m.clone());
    let rendered = render_to_element(form.as_ref(), form_id, &model_snapshot, &COMMANDER);

    const FORM_HEADER_CSS: &str = r#"
        .form-header {
            align-items: center;
            border-bottom: 1px solid var(--line);
            column-gap: var(--space-4);
            display: grid;
            grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr);
            padding-bottom: var(--space-5);
            row-gap: var(--space-3);
        }

        .form-header__id {
            grid-column: 1;
            grid-row: 1;
            justify-self: start;
            min-width: 0;
        }

        .form-header__name {
            font-size: var(--font-size-1);
            grid-column: 2;
            grid-row: 1;
            justify-self: center;
            min-width: 0;
            text-align: center;
        }

        .form-header__actions {
            grid-column: 3;
            grid-row: 1;
            justify-self: end;
        }

        /* narrow: the name takes the top row, the id and the actions share the row below */
        @container (max-width: 560px) {
            .form-header {
                grid-template-columns: minmax(0, 1fr) auto;
            }

            .form-header__name {
                font-size: calc(var(--font-size-1) * 1.25);
                grid-column: 1 / -1;
                grid-row: 1;
            }

            .form-header__id {
                grid-column: 1;
                grid-row: 2;
            }

            .form-header__actions {
                grid-column: 2;
                grid-row: 2;
            }
        }
    "#;

    rsx! {
        CardLook {
            Card {
                style { {FORM_HEADER_CSS} }

                div { style: "container-type: inline-size;",
                    div { class: "form-header",

                        div { class: "form-header__id",
                            TertiaryButton {
                                label: id_text.clone(),
                                onclick: move |_| {
                                    let js = format!("navigator.clipboard.writeText({:?})", id_text);
                                    document::eval(&js);
                                },
                                description: "Copy Form ID",
                            }
                        }

                        label {
                            class: "form-header__name",
                            style: "
                            color: var(--brand);
                            font-weight: bold;
                            letter-spacing: 0.05em;
                            text-transform: uppercase;
                        ",
                            {form.name()}
                        }

                        div {
                            class: "form-header__actions",
                            style: "display: flex; gap: var(--space-2);",
                            SecondaryButton {
                                label: "Copy",
                                onclick: move |_| {
                                    send(
                                        use_case_home_wire_client::Message::Intent(
                                            use_case_home_wire_client::Intent::CopyForm(form_id),
                                        ),
                                    );
                                },
                            }
                            TertiaryButton {
                                label: "Delete",
                                disabled: is_loading,
                                onclick: move |_| {
                                    send(
                                        use_case_home_wire_client::Message::Intent(
                                            use_case_home_wire_client::Intent::DeleteForm(form_id),
                                        ),
                                    );
                                },
                            }
                        }
                    }
                }

                div { style: "
                    position: relative;
                    padding-top: var(--space-5);
                    overflow: hidden;
                ",
                    {rendered}
                }
            }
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
