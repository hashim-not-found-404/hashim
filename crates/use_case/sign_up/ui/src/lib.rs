use use_case_prelude_ui::*;
use use_case_sign_up_client::Intent;

#[component]
pub fn Component(
    sender: EventHandler<Intent>,
    on_back: EventHandler<()>,
    show_dialog: Dialog,
    user_id: String,
    user_name: Option<String>,
    password: String,
    error_user_id: WarningAndError,
    error_user_name: WarningAndError,
    is_loading: bool,
) -> Element {
    rsx! {
        div {
            style: "
                display: flex;
                justify-content: center;
                align-items: center;
                min-height: 100vh;
            ",

            Card {
                div {
                    style: "
                        display: flex;
                        flex-direction: column;
                        gap: var(--space-5);
                        overflow: hidden;
                        position: relative;
                        min-height: var(--dialog-height);
                        min-width: var(--dialog-width);
                    ",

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
                        operation_name: "sign up",
                        show_dialog,
                    }

                    InputField {
                        disabled: is_loading,
                        label: "Name (Optional)",
                        oninput: move |event: FormEvent| {
                            sender(Intent::UserName(event.value()));
                        },
                        value: user_name.unwrap_or_default(),
                        error: error_user_name,
                    }

                    InputField {
                        disabled: is_loading,
                        label: "User Id",
                        oninput: move |event: FormEvent| {
                            sender(Intent::UserId(event.value()));
                        },
                        value: user_id,
                        error: error_user_id,
                    }

                    PasswordField {
                        disabled: is_loading,
                        label: "Password",
                        oninput: move |event: FormEvent| {
                            sender(Intent::Password(event.value()));
                        },
                        value: password,
                        error: WarningAndError::None,
                    }

                    PrimaryButton {
                        disabled: is_loading,
                        onclick: move |_| {
                            sender(Intent::Submit);
                        },
                        label: "Sign Up",
                    }
                    TertiaryButton {
                        disabled: is_loading,
                        onclick: move |_| {
                            on_back(());
                        },
                        label: "Back",
                    }
                }
            }
        }
    }
}
