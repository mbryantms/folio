//! `users.reader_page_line` replaces `users.default_page_strip`.
//!
//! The reader's thumbnail strip gave way to the page line (the ticks along
//! the bottom edge), whose setting has three values: `off`, `controls`
//! (shown with the top bar) and `always`. `NULL` = never chosen, which the
//! web treats as `controls`.
//!
//! The old flag is dropped, not mapped: `false` was the default, so a
//! reader who never touched it cannot be told from one who turned the strip
//! off, and the line also replaces the scrubber both of them had.

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub(crate) struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "ALTER TABLE users
                    ADD COLUMN IF NOT EXISTS reader_page_line text NULL
                        CONSTRAINT users_reader_page_line_check
                        CHECK (reader_page_line IN ('off', 'controls', 'always')),
                    DROP COLUMN IF EXISTS default_page_strip",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "ALTER TABLE users
                    ADD COLUMN IF NOT EXISTS default_page_strip boolean NOT NULL DEFAULT false,
                    DROP COLUMN IF EXISTS reader_page_line",
            )
            .await?;
        Ok(())
    }
}
