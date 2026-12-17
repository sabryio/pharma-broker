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
    ///
    /// 2: the system prompt carries no rules any more - no field-by-field instructions, no
    /// conditional lines, no "never invent a field". It says what the model is looking at, what to
    /// analyse and the shape of the reply, and the reading is whatever the model makes of the post.
    #[env("AI_PROMPT_VERSION", default = "3")]
    pub prompt_version: String,
}
