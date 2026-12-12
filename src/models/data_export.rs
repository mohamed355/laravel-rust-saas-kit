use laravel::model::{BelongsTo, model};
use laravel::time::{Dates, Timestamp};

use crate::models::User;

/// A data export requested by a user (SPEC-031). The file lives on the
/// private default disk and is downloadable only through its owner.
#[model]
/// Data export.
pub struct DataExport {
    /// Unique identifier.
    pub id: i64,
    /// User this record belongs to.
    pub user_id: i64,
    /// Path of the generated file on the default disk, once the job finished.
    pub path: Option<String>,
    /// When the export stops being available.
    pub expires_at: Timestamp,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,

    #[belongs_to]
    /// User.
    pub user: BelongsTo<User>,
}

impl DataExport {
    /// Whether the file was generated and is still within its retention window.
    pub fn is_downloadable(&self) -> bool {
        self.path.is_some() && !self.expires_at.is_past()
    }
}
