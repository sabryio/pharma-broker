use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Whatsclaw {
    /// Base URL of the gateway, e.g. http://127.0.0.1:3000.
    #[env("WHATSCLAW_BASE_URL", required)]
    pub base_url: String,

    /// API key of the session this application reads and sends through.
    #[env("WHATSCLAW_SESSION_KEY", required)]
    pub session_key: String,

    /// Shared secret the gateway signs webhook deliveries with.
    #[env("WHATSCLAW_WEBHOOK_SECRET", required)]
    pub webhook_secret: String,

    /// The JID of the pharmacist who receives match notifications.
    #[env("WHATSCLAW_OPERATOR_JID")]
    pub operator_jid: Option<String>,
}
