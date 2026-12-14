//! Operator commands for data-subject requests that arrive out of band, by
//! e-mail or support ticket (SPEC-031). Each one does what the privacy page
//! lets a signed-in user do alone, and records the request in the audit
//! trail. Make sure of who asked before you run one, and keep that proof
//! with the request.

use laravel::console::{Console, command};

use crate::actions::{account_deletion, audit, data_export};
use crate::config::privacy::Privacy;
use crate::models::User;

/// Start the data export of the user with an e-mail address, or show the export that already exists.
#[command("privacy:export")]
async fn export(
    /// E-mail address of the user who asked for their data.
    email: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(user) = user_with_email(&email).await? else {
        console.error(format!("No user has the e-mail address {email}."));

        return Ok(1);
    };

    if let Some(export) = data_export::live(user.id).await? {
        match &export.path {
            Some(path) => console.line(format!(
                "Export {} is ready: {path} on the default disk, available until {}.",
                export.id, export.expires_at
            )),
            None => console.line(format!(
                "Export {} is still queued. Run this command again once a queue worker has processed it.",
                export.id
            )),
        }

        return Ok(0);
    }

    let export = data_export::start(&user).await?;
    audit::record(
        None,
        None,
        "privacy.export_requested_by_operator",
        "user",
        Some(user.id),
    )
    .await?;

    console.success(format!(
        "Export {} queued for {}. Run this command again once a queue worker has processed it to see where the file is.",
        export.id, user.email
    ));

    Ok(0)
}

/// Schedule the erasure of the account with an e-mail address. The user can still cancel it.
#[command("privacy:erase")]
async fn erase(
    /// E-mail address of the user who asked for their account to be erased.
    email: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(user) = user_with_email(&email).await? else {
        console.error(format!("No user has the e-mail address {email}."));

        return Ok(1);
    };

    if user.deletion_requested_at.is_some() {
        console.error(format!("The erasure of {email} is already pending."));

        return Ok(1);
    }

    let blockers = account_deletion::blockers(&user).await?;
    if !blockers.is_empty() {
        console.error(format!(
            "{} still owns an organization with other members: {}. The ownership has to be transferred first.",
            email,
            blockers.join(", ")
        ));

        return Ok(1);
    }

    let grace_days = laravel::config().section::<Privacy>().account_deletion_grace_days;
    let confirmed = console
        .confirm(format!("Erase the account of {email} in {grace_days} days?"))
        .default(false)
        .await?;
    if !confirmed {
        console.line("Cancelled. Nothing changed.");

        return Ok(0);
    }

    account_deletion::request(&user).await?;
    audit::record(
        None,
        None,
        "privacy.deletion_requested_by_operator",
        "user",
        Some(user.id),
    )
    .await?;

    console.success(format!(
        "The erasure of {email} is scheduled. The user can cancel it from the privacy page until then."
    ));

    Ok(0)
}

/// The user with this e-mail address. Addresses are stored in lower case.
async fn user_with_email(email: &str) -> laravel::Result<Option<User>> {
    let email = email.trim().to_lowercase();

    User::query().filter(User::email.eq(email)).first().await
}
