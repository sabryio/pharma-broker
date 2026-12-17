use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct AiParser {
    /// OpenAI-compatible endpoint. When unset, the deterministic reader is the only reader.
    #[env("AI_BASE_URL")]
    pub base_url: Option<String>,

    #[env("AI_MODEL", default = "qwen")]
    pub model: String,

    #[env("AI_API_KEY")]
    pub api_key: Option<String>,

    /// Bumped whenever the prompt changes, so two readings are never confused.
    #[env("AI_PROMPT_VERSION", default = "1")]
    pub prompt_version: String,
}
