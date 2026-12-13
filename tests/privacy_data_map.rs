//! The data map and the erasure lists cover every table that names a user
//! (SPEC-031, AC-017). A new table with a `user_id`, `owner_id` or `email`
//! column fails here until it is classified.

use std::collections::HashSet;

use laravel::db;
use laravel::testing::prelude::*;

use app::actions::account_deletion::{ERASED_WITH_ACCOUNT, RETAINED, TRANSFERRED_TO_ORGANIZATION_OWNER};

const DATA_MAP: &str = include_str!("../docs/architecture/privacy-data-map.md");

/// Tables with a column named `column`, from the live schema.
async fn tables_with(column: &str) -> laravel::Result<Vec<String>> {
    let rows = db::query!(
        "SELECT table_name FROM information_schema.columns
         WHERE table_schema = current_schema() AND column_name = {column}
         ORDER BY table_name"
    )
    .select()
    .await?;

    rows.into_iter()
        .map(|row| row.try_get::<String>("table_name"))
        .collect()
}

/// Every table of the live schema.
async fn tables() -> laravel::Result<HashSet<String>> {
    let rows = db::query!(
        "SELECT table_name FROM information_schema.tables
         WHERE table_schema = current_schema() AND table_type = 'BASE TABLE'"
    )
    .select()
    .await?;

    rows.into_iter()
        .map(|row| row.try_get::<String>("table_name"))
        .collect()
}

/// The name in backticks that opens the row's first cell.
fn row_table(line: &str) -> Option<&str> {
    Some(line.strip_prefix("| `")?.split_once('`')?.0)
}

/// The last cell of the table's row in the data map: how it ends at erasure.
fn erasure_of(table: &str) -> Option<String> {
    let row = DATA_MAP.lines().find(|line| row_table(line) == Some(table))?;

    let cells: Vec<&str> = row.split('|').map(str::trim).collect();
    let erasure = *cells.iter().rev().find(|cell| !cell.is_empty())?;

    (!erasure.is_empty()).then(|| erasure.to_string())
}

#[laravel::test]
async fn every_table_that_names_a_user_is_classified(app: Application) -> laravel::Result<()> {
    let _ = &app;

    let mut user_tables = tables_with("user_id").await?;
    user_tables.extend(tables_with("owner_id").await?);

    for table in &user_tables {
        let erased = ERASED_WITH_ACCOUNT.contains(&table.as_str());
        let transferred = TRANSFERRED_TO_ORGANIZATION_OWNER.contains(&table.as_str());
        let retained = RETAINED.iter().any(|(name, _)| name == table);

        assert!(
            erased || transferred || retained,
            "`{table}` has a column that names a user, but it is in none of the lists in src/actions/account_deletion.rs"
        );

        let erasure = erasure_of(table)
            .unwrap_or_else(|| panic!("`{table}` has no row in docs/architecture/privacy-data-map.md"));
        if retained {
            assert!(
                erasure.contains("retained"),
                "the data map does not say that `{table}` is retained: {erasure}"
            );
        }
        if erased {
            assert!(
                erasure.contains("erased"),
                "the data map does not say that `{table}` is erased: {erasure}"
            );
        }
        if transferred {
            assert!(
                erasure.contains("transferred"),
                "the data map does not say that `{table}` is transferred: {erasure}"
            );
        }
    }

    Ok(())
}

#[laravel::test]
async fn the_erasure_lists_name_tables_that_name_a_user(app: Application) -> laravel::Result<()> {
    let _ = &app;

    let tables = tables().await?;
    let mut user_tables = tables_with("user_id").await?;
    user_tables.extend(tables_with("owner_id").await?);

    let mut listed = ERASED_WITH_ACCOUNT.to_vec();
    listed.extend(TRANSFERRED_TO_ORGANIZATION_OWNER);
    listed.extend(RETAINED.iter().map(|(table, _)| *table));

    for table in listed {
        // The Community edition has no Pro tables.
        if tables.contains(table) {
            assert!(
                user_tables.contains(&table.to_string()),
                "`{table}` is in an erasure list but has no column that names a user"
            );
        }
    }

    Ok(())
}

#[laravel::test]
async fn every_table_with_an_e_mail_address_is_in_the_data_map(app: Application) -> laravel::Result<()> {
    let _ = &app;

    for table in tables_with("email").await? {
        assert!(
            erasure_of(&table).is_some(),
            "`{table}` holds an e-mail address but has no row in docs/architecture/privacy-data-map.md"
        );
    }

    Ok(())
}
