use laravel::config::Section;

/// Data protection settings (SPEC-031).
#[derive(Debug, Clone, Section)]
pub struct Privacy {
    /// Contact of the data protection officer, shown on the legal pages.
    #[env("PRIVACY_DPO_EMAIL")]
    pub dpo_email: Option<String>,

    /// Days an account-deletion request waits before the account is erased.
    #[env("ACCOUNT_DELETION_GRACE_DAYS", default = 14)]
    pub account_deletion_grace_days: i64,

    /// Days a generated data export stays available for download.
    #[env("DATA_EXPORT_RETENTION_DAYS", default = 7)]
    pub data_export_retention_days: i64,

    /// Shows the cookie banner and the consent controls. Enable only when the application sets non-essential cookies.
    #[env("COOKIE_CONSENT_ENABLED", default = false)]
    pub cookie_consent_enabled: bool,

    /// Days failed queue jobs are kept. Their payloads may hold personal data.
    #[env("FAILED_JOBS_RETENTION_DAYS", default = 30)]
    pub failed_jobs_retention_days: i64,

    /// Days a visitor's consent decisions are kept. A signed-in user's decisions stay until the account is erased.
    #[env("CONSENT_RECORD_RETENTION_DAYS", default = 365)]
    pub consent_record_retention_days: i64,
}
