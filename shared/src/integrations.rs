//! Integration table: the seven integrations, their providers and the wording of the artifact.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Field {
    pub key: &'static str,
    pub label: &'static str,
    pub secret: bool,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Provider {
    pub id: &'static str,
    pub label: &'static str,
    /// "api_key" or "oauth"
    pub auth: &'static str,
    pub fields: &'static [Field],
    pub needs: &'static str,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Integration {
    pub key: &'static str,
    pub label: &'static str,
    pub empty_msg: &'static str,
    pub needs: &'static str,
    pub providers: &'static [Provider],
    /// settings the Configure dialog may edit
    pub config_keys: &'static [&'static str],
}

const KEY: &[Field] = &[Field {
    key: "api_key",
    label: "API key",
    secret: true,
}];
const SECRET: &[Field] = &[Field {
    key: "api_key",
    label: "Secret key",
    secret: true,
}];

pub const INTEGRATIONS: &[Integration] = &[
    Integration { key: "email", label: "Email provider",
        empty_msg: "No email provider is connected. Automatic email steps will wait until one is connected.",
        needs: "Sending, tracking and inbox sync need an email provider (for example Gmail, Microsoft 365 or SMTP) added as an adapter with send, receive and tracking functions.",
        config_keys: &["from_name", "from_email", "sync_replies", "stop_followups_on_reply"],
        providers: &[
            Provider { id: "sendgrid", label: "SendGrid", auth: "api_key", fields: KEY, needs: "A SendGrid API key with mail send access." },
            Provider { id: "resend", label: "Resend", auth: "api_key", fields: KEY, needs: "A Resend API key." },
            Provider { id: "mailgun", label: "Mailgun", auth: "api_key", fields: &[Field { key: "api_key", label: "API key", secret: true }, Field { key: "domain", label: "Sending domain", secret: false }], needs: "A Mailgun API key and a verified sending domain." },
            Provider { id: "gmail", label: "Gmail", auth: "oauth", fields: &[], needs: "A Google OAuth client set up by the server owner." },
            Provider { id: "outlook", label: "Microsoft 365", auth: "oauth", fields: &[], needs: "A Microsoft OAuth client set up by the server owner." },
        ] },
    Integration { key: "ai", label: "AI calling provider",
        empty_msg: "No AI calling provider is connected. AI call steps will wait until one is connected.",
        needs: "AI calls need an AI voice calling provider with an API key and a phone number it may call from.",
        config_keys: &["assistant_id", "phone_number_id", "record_calls"],
        providers: &[
            Provider { id: "vapi", label: "Vapi", auth: "api_key", fields: KEY, needs: "A Vapi private API key." },
            Provider { id: "retell", label: "Retell", auth: "api_key", fields: KEY, needs: "A Retell API key." },
        ] },
    Integration { key: "calendar", label: "Calendar",
        empty_msg: "No calendar is connected, so booked meetings are only recorded when you enter them.",
        needs: "Connect Google Calendar or Microsoft Outlook so the app can read availability and create events. It needs OAuth access for each host.",
        config_keys: &["calendar_id", "prevent_double_booking", "sync_external"],
        providers: &[
            Provider { id: "google_calendar", label: "Google Calendar", auth: "oauth", fields: &[], needs: "A Google OAuth client set up by the server owner." },
            Provider { id: "outlook_calendar", label: "Microsoft Outlook", auth: "oauth", fields: &[], needs: "A Microsoft OAuth client set up by the server owner." },
        ] },
    Integration { key: "llm", label: "AI text provider",
        empty_msg: "No AI provider is connected. AI writing and research steps stay unavailable.",
        needs: "An AI text provider with an API key lets the assistant write drafts, summaries and research.",
        config_keys: &["model"],
        providers: &[
            Provider { id: "anthropic", label: "Anthropic", auth: "api_key", fields: KEY, needs: "An Anthropic API key." },
            Provider { id: "openai", label: "OpenAI", auth: "api_key", fields: KEY, needs: "An OpenAI API key." },
        ] },
    Integration { key: "phone", label: "Phone calling",
        empty_msg: "No phone calling provider is connected. You can only log calls by hand.",
        needs: "Browser or phone calling needs a telephony provider with a verified number.",
        config_keys: &["from_number"],
        providers: &[
            Provider { id: "twilio", label: "Twilio", auth: "api_key", fields: &[Field { key: "account_sid", label: "Account SID", secret: false }, Field { key: "auth_token", label: "Auth token", secret: true }], needs: "A Twilio Account SID and auth token." },
            Provider { id: "telnyx", label: "Telnyx", auth: "api_key", fields: KEY, needs: "A Telnyx API key." },
        ] },
    Integration { key: "video", label: "Video meetings",
        empty_msg: "No video provider is connected. Meetings are booked without a video link.",
        needs: "A video provider (for example Zoom or Google Meet) creates meeting links automatically.",
        config_keys: &["default_duration_min"],
        providers: &[
            Provider { id: "zoom", label: "Zoom", auth: "oauth", fields: &[], needs: "A Zoom OAuth app set up by the server owner." },
            Provider { id: "google_meet", label: "Google Meet", auth: "oauth", fields: &[], needs: "A Google OAuth client set up by the server owner." },
        ] },
    Integration { key: "pay", label: "Payment provider",
        empty_msg: "No payment provider is connected. Escrow and payment statuses are tracked by hand.",
        needs: "A verified payment provider is needed before the app can show confirmed payments or escrow.",
        config_keys: &["currency"],
        providers: &[
            Provider { id: "stripe", label: "Stripe", auth: "api_key", fields: SECRET, needs: "A Stripe secret key (restricted key with read access is enough to connect)." },
        ] },
];

pub fn integration(key: &str) -> Option<&'static Integration> {
    INTEGRATIONS.iter().find(|i| i.key == key)
}

pub fn provider(int_key: &str, id: &str) -> Option<&'static Provider> {
    integration(int_key)?.providers.iter().find(|p| p.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seven_integrations_each_with_a_provider() {
        assert_eq!(INTEGRATIONS.len(), 7);
        assert!(INTEGRATIONS.iter().all(|i| !i.providers.is_empty()));
        assert!(provider("pay", "stripe").is_some());
    }
}
