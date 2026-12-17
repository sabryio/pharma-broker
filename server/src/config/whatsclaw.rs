use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Whatsclaw {
    /// Base URL of the gateway, e.g. http://127.0.0.1:3000.
    #[env("WHATSCLAW_BASE_URL", required)]
    pub base_url: String,

    /// API key of the session this application reads and sends through.
    #[env("WHATSCLAW_SESSION_KEY", required)]
    pub session_key: String,

    /// The secret the gateway signs deliveries to *this* endpoint with. It is ours alone: other
    /// endpoints on the same session have their own, so rotating it means restarting this app and
    /// nothing else, and nothing here may assume campclaw's secret is the same.
    #[env("WHATSCLAW_WEBHOOK_SECRET", required)]
    pub webhook_secret: String,

    /// Media bigger than this is refused and recorded, never truncated.
    #[env("WHATSCLAW_MEDIA_MAX_BYTES", default = 8388608)]
    pub media_max_bytes: usize,

    /// Where fetched media is written.
    #[env("WHATSCLAW_MEDIA_DIR", default = "storage/app/media")]
    pub media_dir: String,

    /// The JID of the pharmacist who receives match notifications.
    #[env("WHATSCLAW_OPERATOR_JID")]
    pub operator_jid: Option<String>,
}
