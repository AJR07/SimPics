use crate::{
    db::{
        schema::screenshot::{ActiveModel, Column, Entity, Model, OptionalModel, Tags},
        utils::{DB_CONN, DbError, conn, full_update_frontend},
    },
    fs,
};
use sea_orm::{
    ActiveValue::NotSet, ColumnTrait, Database, DatabaseConnection, EntityTrait, IntoActiveModel,
    QueryFilter, sea_query::Expr,
};
use tauri::AppHandle;

pub async fn init(app: AppHandle) -> Result<DatabaseConnection, Box<dyn std::error::Error>> {
    let mut full_path = dirs::data_local_dir().unwrap();
    full_path.push("simpics");

    // create directories if not exist
    std::fs::create_dir_all(&full_path)?;

    full_path.push("data.db");
    let full_path_str = full_path.to_str().unwrap().to_string();

    // connect to db
    tracing::info!(
        "{}",
        format!("Directory: sqlite:///{}?mode=rwc", full_path_str)
    );
    let db: DatabaseConnection =
        Database::connect(format!("sqlite:///{}?mode=rwc", full_path_str)).await?;

    // lock db connection
    DB_CONN.set(db.to_owned()).unwrap();

    // sync entity schema
    db.get_schema_builder().register(Entity).sync(&db).await?;

    // scan and implement changes
    fs::scan::apply_full_changes(app).await?; // for now, unwrap

    Ok(db)
}

fn validate_coordinates(latitude: Option<i32>, longitude: Option<i32>) -> Result<(), DbError> {
    match (latitude, longitude) {
        (None, None) => Ok(()),
        (Some(latitude), Some(longitude))
            if (-90_000_000..=90_000_000).contains(&latitude)
                && (-180_000_000..=180_000_000).contains(&longitude) =>
        {
            Ok(())
        }
        _ => Err(DbError::InvalidCoordinates),
    }
}

// If entry not found, returned as None
#[tauri::command]
pub async fn get_entry(id: i64) -> Result<Option<simpics_shared::ScreenshotEntry>, DbError> {
    Ok(get_entry_model(id).await?.map(Into::into))
}

pub(crate) async fn get_entry_model(id: i64) -> Result<Option<Model>, DbError> {
    let db_conn = conn()?;
    Ok(Entity::find_by_id(id).one(db_conn).await?)
}

pub async fn get_entry_by_name(name: String) -> Result<Option<Model>, DbError> {
    let db_conn = conn()?;
    Entity::find()
        .filter(Column::Name.eq(name))
        .one(db_conn)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn delete_entry(id: i64) -> Result<bool, DbError> {
    let db_conn = conn()?;
    let result = Entity::delete_by_id(id).exec(db_conn).await?;

    match result.rows_affected {
        0 => Ok(false),
        1 => {
            full_update_frontend().await?;
            Ok(true)
        }
        _ => Err(DbError::MultipleRowsDeleted),
    }
}

pub async fn delete_entry_by_name(name: String) -> Result<bool, DbError> {
    let Some(entry) = get_entry_by_name(name).await? else {
        return Ok(false);
    };
    delete_entry(entry.id).await
}

#[tauri::command]
pub async fn insert_entry(new_entry: Model) -> Result<(), DbError> {
    validate_coordinates(new_entry.latitude, new_entry.longitude)?;

    let db_conn = conn()?;
    let active_new_entry = ActiveModel {
        id: NotSet,
        ..new_entry.into_active_model()
    };
    Entity::insert(active_new_entry).exec(db_conn).await?;

    // update frontend
    full_update_frontend().await?;
    Ok(())
}

pub(crate) async fn update_entry_model(id: i64, updated: OptionalModel) -> Result<bool, DbError> {
    let db_conn = conn()?;
    let Some(current) = Entity::find_by_id(id).one(db_conn).await? else {
        return Ok(false);
    };

    validate_coordinates(
        updated.latitude.map(Some).unwrap_or(current.latitude),
        updated.longitude.map(Some).unwrap_or(current.longitude),
    )?;

    let mut query = Entity::update_many().filter(Column::Id.eq(id));
    let mut has_updates = false;

    macro_rules! apply_update {
        ($field:ident, $column:ident) => {
            if let Some(value) = updated.$field {
                query = query.col_expr(Column::$column, Expr::value(value));
                has_updates = true;
            }
        };
    }

    apply_update!(name, Name);
    apply_update!(date_file, DateFile);
    apply_update!(path, Path);
    apply_update!(is_favorite, IsFavorite);
    apply_update!(notes, Notes);
    apply_update!(tags, Tags);
    apply_update!(simulator, Simulator);
    apply_update!(aircraft, Aircraft);
    apply_update!(date_sim, DateSim);
    apply_update!(phase_of_flight, PhaseOfFlight);
    apply_update!(latitude, Latitude);
    apply_update!(longitude, Longitude);
    apply_update!(altitude, Altitude);

    // Avoid executing an update with no columns.
    if !has_updates {
        return Err(DbError::NoCommandedUpdate);
    }

    let result = query.exec(db_conn).await?;

    if result.rows_affected == 1 {
        full_update_frontend().await?;
        Ok(true)
    } else {
        Ok(false)
    }
}

#[tauri::command]
pub async fn update_entry(
    id: i64,
    updated: simpics_shared::OptionalScreenshotEntry,
) -> Result<bool, DbError> {
    if updated.id.is_some()
        || updated.name.is_some()
        || updated.date_file.is_some()
        || updated.path.is_some()
    {
        return Err(DbError::ImmutableScreenshotFields);
    }

    update_entry_model(
        id,
        OptionalModel {
            id: None,
            name: None,
            date_file: None,
            path: None,
            is_favorite: updated.is_favorite,
            notes: updated.notes,
            tags: updated.tags.map(Tags),
            simulator: updated.simulator,
            aircraft: updated.aircraft,
            date_sim: updated.date_sim,
            phase_of_flight: updated.phase_of_flight,
            latitude: updated.latitude,
            longitude: updated.longitude,
            altitude: updated.altitude,
        },
    )
    .await
}

#[tauri::command]
pub async fn get_full_table() -> Result<Vec<simpics_shared::ScreenshotEntry>, DbError> {
    let rows = get_all_models().await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub(crate) async fn get_all_models() -> Result<Vec<Model>, DbError> {
    let db_conn = conn()?;
    Ok(Entity::find().all(db_conn).await?)
}

pub async fn close() -> Result<(), DbError> {
    let db_conn = conn()?.clone();
    db_conn.close().await?;
    tracing::info!("Database closed successfully");
    Ok(())
}
