use laravel::mail::{Mailable, Message};

/// Tells the user that a requested data export is ready (SPEC-031).
pub struct ExportReady {
    /// Privacy page, where the export is downloaded.
    pub privacy_url: String,
    /// Locale.
    pub locale: String,
}

impl Mailable for ExportReady {
    fn build(&self) -> laravel::Result<Message> {
        Ok(Message::new()
            .subject(crate::support::i18n::export_ready_subject(&self.locale))
            .text(crate::support::i18n::export_ready_body(&self.locale, &self.privacy_url)))
    }
}

/// Confirms that an account deletion was requested and can still be withdrawn.
pub struct DeletionRequested {
    /// Days until the account is erased.
    pub grace_days: i64,
    /// Privacy page, where the request can be withdrawn.
    pub privacy_url: String,
    /// Locale.
    pub locale: String,
}

impl Mailable for DeletionRequested {
    fn build(&self) -> laravel::Result<Message> {
        Ok(Message::new()
            .subject(crate::support::i18n::deletion_requested_subject(&self.locale))
            .text(crate::support::i18n::deletion_requested_body(
                &self.locale,
                self.grace_days,
                &self.privacy_url,
            )))
    }
}

/// Confirms that a deletion request was withdrawn.
pub struct DeletionCancelled {
    /// Privacy page.
    pub privacy_url: String,
    /// Locale.
    pub locale: String,
}

impl Mailable for DeletionCancelled {
    fn build(&self) -> laravel::Result<Message> {
        Ok(Message::new()
            .subject(crate::support::i18n::deletion_cancelled_subject(&self.locale))
            .text(crate::support::i18n::deletion_cancelled_body(
                &self.locale,
                &self.privacy_url,
            )))
    }
}

/// Tells the user why the account could not be erased.
pub struct DeletionBlocked {
    /// Why erasure stopped.
    pub reason: String,
    /// Privacy page.
    pub privacy_url: String,
    /// Locale.
    pub locale: String,
}

impl Mailable for DeletionBlocked {
    fn build(&self) -> laravel::Result<Message> {
        Ok(Message::new()
            .subject(crate::support::i18n::deletion_blocked_subject(&self.locale))
            .text(crate::support::i18n::deletion_blocked_body(
                &self.locale,
                &self.reason,
                &self.privacy_url,
            )))
    }
}

/// Asks the owner of a new address to confirm an e-mail change.
pub struct EmailChangeRequested {
    /// Confirm url.
    pub confirm_url: String,
    /// Locale.
    pub locale: String,
}

impl Mailable for EmailChangeRequested {
    fn build(&self) -> laravel::Result<Message> {
        Ok(Message::new()
            .subject(crate::support::i18n::email_change_subject(&self.locale))
            .text(crate::support::i18n::email_change_body(&self.locale, &self.confirm_url)))
    }
}
