use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            // The model is the only reader now. A test that wants a reading installs a fake answer
            // for the post it delivers; a test that does not care about readings lets the call fail,
            // which is the same thing a shop sees when the model is unreachable.
            ("AI_BASE_URL", "https://ai.test/v1"),
            ("AI_MODEL", "test-model"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            // Tests own a throwaway database, never the one the machine is running on.
            // A throwaway database per test: the connection string is what picks sqlite, not
            // DB_CONNECTION alone, and tests never touch the file the machine is running on.
            ("DATABASE_URL", "sqlite://:memory:?mode=rwc"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}
