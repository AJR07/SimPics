use sea_orm_migration::sea_orm::{DbBackend, Statement};
use sea_orm_migration::{prelude::*, schema::*};

pub struct Migration;

// The table being replaced during the forward migration.
#[derive(DeriveIden)]
enum ScreenshotEntry {
    #[sea_orm(iden = "ScreenshotEntry")]
    Table,
}

// The post-migration schema, built separately because SQLite cannot alter a primary key.
#[derive(DeriveIden)]
enum ScreenshotEntryNew {
    #[sea_orm(iden = "ScreenshotEntry_new")]
    Table,
    Id,
    Name,
    DateFile,
    Path,
    IsFavorite,
    Notes,
    Tags,
    Simulator,
    Aircraft,
    DateSim,
    PhaseOfFlight,
    Latitude,
    Longitude,
    Altitude,
}

// The barebones schema that existed before this migration.
#[derive(DeriveIden)]
enum ScreenshotEntryLegacy {
    #[sea_orm(iden = "ScreenshotEntry_legacy")]
    Table,
    Name,
    Date,
    Path,
}

async fn source_column(
    manager: &SchemaManager<'_>,
    column: &'static str,
    expression: &'static str,
    fallback: &'static str,
) -> Result<&'static str, DbErr> {
    // Older databases may not have all of the newer metadata columns yet.
    if manager.has_column("ScreenshotEntry", column).await? {
        Ok(expression)
    } else {
        Ok(fallback)
    }
}

async fn id_is_primary_key(manager: &SchemaManager<'_>) -> Result<bool, DbErr> {
    // SQLite reports the declared type and primary-key position through this pragma.
    let columns = manager
        .get_connection()
        .query_all_raw(Statement::from_string(
            DbBackend::Sqlite,
            "PRAGMA table_info('ScreenshotEntry')".to_owned(),
        ))
        .await?;

    for column in columns {
        let name: String = column.try_get("", "name")?;
        let column_type: String = column.try_get("", "type")?;
        let primary_key_position: i64 = column.try_get("", "pk")?;
        if name == "id" && column_type.eq_ignore_ascii_case("INTEGER") && primary_key_position > 0 {
            return Ok(true);
        }
    }

    Ok(false)
}

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261205_144941_sim_properties_and_schema_overhaul"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    fn use_transaction(&self) -> Option<bool> {
        // SQLite defaults to non-transactional migrations; the table swap must be atomic.
        Some(true)
    }

    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // A missing table is created by the application's entity schema sync; an existing integer
        // ID primary key means the migration has already been applied.
        if !manager.has_table("ScreenshotEntry").await? || id_is_primary_key(manager).await? {
            return Ok(());
        }

        // SQLite cannot change a table's primary key in place, so copy rows into a replacement.
        // A failed transactional attempt leaves the source table intact, so this staging table is disposable.
        if manager.has_table("ScreenshotEntry_new").await? {
            manager
                .drop_table(Table::drop().table(ScreenshotEntryNew::Table).to_owned())
                .await?;
        }

        // Defaults let older rows acquire fields that did not exist in earlier schemas.
        manager
            .create_table(
                Table::create()
                    .table(ScreenshotEntryNew::Table)
                    .col(
                        integer(ScreenshotEntryNew::Id)
                            .not_null()
                            .primary_key()
                            .auto_increment(),
                    )
                    .col(string(ScreenshotEntryNew::Name).not_null())
                    .col(timestamp_with_time_zone(ScreenshotEntryNew::DateFile).not_null())
                    .col(string(ScreenshotEntryNew::Path).not_null().default(""))
                    .col(
                        boolean(ScreenshotEntryNew::IsFavorite)
                            .not_null()
                            .default(false),
                    )
                    .col(string(ScreenshotEntryNew::Notes).not_null().default(""))
                    .col(
                        json(ScreenshotEntryNew::Tags)
                            .not_null()
                            .default(Expr::cust("'[]'")),
                    )
                    .col(string_null(ScreenshotEntryNew::Simulator))
                    .col(string_null(ScreenshotEntryNew::Aircraft))
                    .col(timestamp_with_time_zone_null(ScreenshotEntryNew::DateSim))
                    .col(string_null(ScreenshotEntryNew::PhaseOfFlight))
                    .col(integer_null(ScreenshotEntryNew::Latitude))
                    .col(integer_null(ScreenshotEntryNew::Longitude))
                    .col(integer_null(ScreenshotEntryNew::Altitude))
                    .to_owned(),
            )
            .await?;

        let has_date_file = manager.has_column("ScreenshotEntry", "date_file").await?;
        let has_date = manager.has_column("ScreenshotEntry", "date").await?;
        // Support both the old `date` name and the newer `date_file` name without losing values.
        let date_source = match (has_date_file, has_date) {
            (true, true) => "COALESCE(date_file, date, datetime('now'))",
            (true, false) => "COALESCE(date_file, datetime('now'))",
            (false, true) => "COALESCE(date, datetime('now'))",
            (false, false) => "datetime('now')",
        };
        let has_favorite = manager.has_column("ScreenshotEntry", "is_favorite").await?;
        let has_legacy_favorite = manager.has_column("ScreenshotEntry", "fav").await?;
        // Preserve the newer field when present; otherwise carry over the old `fav` value.
        let favorite_source = if has_favorite {
            "COALESCE(is_favorite, 0)"
        } else if has_legacy_favorite {
            "COALESCE(fav, 0)"
        } else {
            "0"
        };
        let path_source = source_column(manager, "path", "COALESCE(path, name)", "name").await?;
        let notes = source_column(manager, "notes", "COALESCE(notes, '')", "''").await?;
        let tags = source_column(manager, "tags", "COALESCE(tags, '[]')", "'[]'").await?;
        // Simulator fields are nullable, so missing columns naturally become NULL.
        let simulator = source_column(manager, "simulator", "simulator", "NULL").await?;
        let aircraft = source_column(manager, "aircraft", "aircraft", "NULL").await?;
        let date_sim = source_column(manager, "date_sim", "date_sim", "NULL").await?;
        let phase_of_flight =
            source_column(manager, "phase_of_flight", "phase_of_flight", "NULL").await?;
        let has_latitude = manager.has_column("ScreenshotEntry", "latitude").await?;
        let has_longitude = manager.has_column("ScreenshotEntry", "longitude").await?;
        // Keep only complete, in-range coordinate pairs; the target model treats them as a pair.
        let (latitude, longitude) = if has_latitude && has_longitude {
            (
                "CASE WHEN latitude BETWEEN -90000000 AND 90000000 \
                      AND longitude BETWEEN -180000000 AND 180000000 \
                 THEN latitude END",
                "CASE WHEN latitude BETWEEN -90000000 AND 90000000 \
                      AND longitude BETWEEN -180000000 AND 180000000 \
                 THEN longitude END",
            )
        } else {
            ("NULL", "NULL")
        };
        let altitude = source_column(manager, "altitude", "altitude", "NULL").await?;

        // SQLite's rowid gives each existing record a unique ID that stays with it after the swap.
        let copy_rows = format!(
            "INSERT INTO \"ScreenshotEntry_new\" \
             (id, name, date_file, path, is_favorite, notes, tags, simulator, aircraft, \
              date_sim, phase_of_flight, latitude, longitude, altitude) \
             SELECT rowid, name, {date_source}, {path_source}, {favorite_source}, \
                    {notes}, {tags}, {simulator}, {aircraft}, {date_sim}, \
                    {phase_of_flight}, {latitude}, {longitude}, {altitude} \
             FROM \"ScreenshotEntry\""
        );
        manager
            .get_connection()
            .execute_unprepared(&copy_rows)
            .await?;

        // Swap only after the copy succeeds so the original table remains available on failure.
        manager
            .drop_table(Table::drop().table(ScreenshotEntry::Table).to_owned())
            .await?;
        manager
            .get_connection()
            .execute_unprepared("ALTER TABLE \"ScreenshotEntry_new\" RENAME TO \"ScreenshotEntry\"")
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Nothing to roll back if this database has no screenshot table or no ID column.
        if !manager.has_table("ScreenshotEntry").await?
            || !manager.has_column("ScreenshotEntry", "id").await?
        {
            return Ok(());
        }

        // The barebones schema uses `name` as its primary key, so rollback cannot keep duplicate names.
        let duplicate_name = manager
            .get_connection()
            .query_one_raw(Statement::from_string(
                DbBackend::Sqlite,
                "SELECT name FROM \"ScreenshotEntry\" \
                 GROUP BY name HAVING COUNT(*) > 1 LIMIT 1"
                    .to_owned(),
            ))
            .await?;
        if duplicate_name.is_some() {
            return Err(DbErr::Migration(
                "Cannot restore the name primary key: duplicate screenshot names exist.".to_owned(),
            ));
        }

        if manager.has_table("ScreenshotEntry_legacy").await? {
            manager
                .drop_table(Table::drop().table(ScreenshotEntryLegacy::Table).to_owned())
                .await?;
        }

        // Restore only the original file metadata: name, capture date, and path.
        manager
            .create_table(
                Table::create()
                    .table(ScreenshotEntryLegacy::Table)
                    .col(string(ScreenshotEntryLegacy::Name).not_null().primary_key())
                    .col(timestamp_with_time_zone_null(ScreenshotEntryLegacy::Date))
                    .col(string(ScreenshotEntryLegacy::Path).default(""))
                    .to_owned(),
            )
            .await?;

        // Drop the generated ID and the newer metadata columns; rename date_file to the old date field.
        manager
            .get_connection()
            .execute_unprepared(
                "INSERT INTO \"ScreenshotEntry_legacy\" \
                 (name, date, path) \
                 SELECT name, date_file, path \
                 FROM \"ScreenshotEntry\"",
            )
            .await?;

        // Replace the ID-based table with the restored legacy schema.
        manager
            .drop_table(Table::drop().table(ScreenshotEntry::Table).to_owned())
            .await?;
        manager
            .get_connection()
            .execute_unprepared(
                "ALTER TABLE \"ScreenshotEntry_legacy\" RENAME TO \"ScreenshotEntry\"",
            )
            .await?;
        Ok(())
    }
}
