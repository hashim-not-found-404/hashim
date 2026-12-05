use use_case_prelude_ui::hosh_hosh_ui_dioxus::WarningAndError;
use use_case_prelude_ui::hosh_hosh_ui_dioxus::style_simple::InputField;
use use_case_prelude_ui::hosh_hosh_ui_dioxus::style_simple::PasswordField;
use use_case_prelude_ui::hosh_hosh_ui_dioxus::style_simple::PrimaryButton;
use use_case_prelude_ui::hosh_hosh_ui_dioxus::style_simple::TertiaryButton;
use use_case_prelude_ui::*;
use use_case_sign_in_client::Intent;

#[component]
pub fn Component(
    sender: EventHandler<Intent>,
    on_go_to_sign_up: EventHandler<()>,
    show_dialog: Dialog,
    user_id: String,
    password: String,
    error_user_id: WarningAndError,
    error_password: WarningAndError,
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

            div {
                style: "
                    display: flex;
                    flex-direction: column;
                    gap: 24px;
                    padding: 24px;
                    border: 1px solid var(--brand);
                    border-radius: var(--radius);
                    position: relative;
                    overflow: hidden;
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
                    operation_name: "sign in",
                    show_dialog,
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
                    label: "Password",
                    disabled: is_loading,
                    oninput: move |p: FormEvent| {
                        sender(Intent::Password(p.value()));
                    },
                    value: password,
                    error: error_password,
                }

                PrimaryButton {
                    disabled: is_loading,
                    onclick: move |_| {
                        sender(Intent::Submit);
                    },
                    label: "Sign In",
                }
                TertiaryButton {
                    disabled: is_loading,
                    onclick: move |_| {
                        on_go_to_sign_up(());
                    },
                    label: "Sign Up",
                }
            }
        }
    }
}
