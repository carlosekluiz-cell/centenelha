use anyhow::Result;
use shared_ingest::csv_loader::normalize_brazilian_decimal;
use sqlx::PgPool;
use tracing::{info, warn};
use std::collections::HashMap;

pub async fn ingest(pool: &PgPool) -> Result<usize> {
    info!("Starting INMET solar irradiation ingestion");

    // INMET provides bulk annual ZIP files with weather station data
    // For initial implementation, we compute solar potential per municipality
    // from existing station data or reference tables

    // Check if we already have solar potential data
    let existing: (Option<i64>,) = sqlx::query_as(
        "SELECT COUNT(*)::bigint FROM centelha.solar_potential"
    )
    .fetch_one(pool)
    .await?;

    if existing.0.unwrap_or(0) > 0 {
        info!(existing = existing.0.unwrap_or(0), "Solar potential data already exists, skipping");
        return Ok(0);
    }

    // Populate solar potential with Brazilian reference values by state
    // These are averages from INPE/LABREN atlas data
    let state_ghi: HashMap<&str, (f64, f64, f64, f64, f64)> = HashMap::from([
        // (GHI, DNI, DHI, optimal_tilt, annual_yield_kwh_kwp)
        ("AC", (4.5, 3.8, 2.2, 10.0, 1350.0)),
        ("AL", (5.4, 4.8, 2.4, 9.5, 1620.0)),
        ("AM", (4.3, 3.5, 2.3, 3.0, 1290.0)),
        ("AP", (4.6, 3.9, 2.3, 2.0, 1380.0)),
        ("BA", (5.5, 5.2, 2.3, 13.0, 1650.0)),
        ("CE", (5.6, 5.0, 2.5, 5.0, 1680.0)),
        ("DF", (5.2, 4.8, 2.2, 15.5, 1560.0)),
        ("ES", (4.9, 4.2, 2.3, 20.0, 1470.0)),
        ("GO", (5.3, 4.9, 2.2, 16.0, 1590.0)),
        ("MA", (5.2, 4.5, 2.5, 5.0, 1560.0)),
        ("MG", (5.3, 4.9, 2.3, 19.0, 1590.0)),
        ("MS", (5.1, 4.6, 2.2, 22.0, 1530.0)),
        ("MT", (5.0, 4.4, 2.3, 15.0, 1500.0)),
        ("PA", (4.5, 3.7, 2.4, 3.0, 1350.0)),
        ("PB", (5.6, 5.1, 2.4, 7.0, 1680.0)),
        ("PE", (5.4, 4.9, 2.4, 8.0, 1620.0)),
        ("PI", (5.5, 5.0, 2.4, 7.0, 1650.0)),
        ("PR", (4.8, 4.2, 2.1, 25.0, 1440.0)),
        ("RJ", (4.8, 4.0, 2.3, 23.0, 1440.0)),
        ("RN", (5.7, 5.2, 2.4, 6.0, 1710.0)),
        ("RO", (4.6, 3.9, 2.3, 10.0, 1380.0)),
        ("RR", (4.7, 4.0, 2.3, 3.0, 1410.0)),
        ("RS", (4.6, 4.0, 2.0, 29.0, 1380.0)),
        ("SC", (4.5, 3.8, 2.0, 27.0, 1350.0)),
        ("SE", (5.3, 4.7, 2.4, 11.0, 1590.0)),
        ("SP", (4.9, 4.3, 2.2, 23.5, 1470.0)),
        ("TO", (5.1, 4.5, 2.4, 10.0, 1530.0)),
    ]);

    // Get all municipalities with their state
    let municipalities: Vec<(i32, String)> = sqlx::query_as(
        "SELECT id, state_abbr FROM shared.municipalities"
    )
    .fetch_all(pool)
    .await?;

    let mut count = 0usize;

    for (muni_id, state) in &municipalities {
        let (ghi, dni, dhi, tilt, annual_yield) = state_ghi
            .get(state.as_str())
            .copied()
            .unwrap_or((4.8, 4.0, 2.2, 15.0, 1440.0));

        let result = sqlx::query(
            r#"INSERT INTO centelha.solar_potential
               (municipality_id, avg_ghi_kwh_m2_day, avg_dni_kwh_m2_day,
                avg_dhi_kwh_m2_day, optimal_tilt_degrees, annual_yield_kwh_kwp,
                performance_ratio, source)
               VALUES ($1, $2, $3, $4, $5, $6, 0.80, 'inpe_reference')
               ON CONFLICT (municipality_id) DO UPDATE SET
                   avg_ghi_kwh_m2_day = EXCLUDED.avg_ghi_kwh_m2_day,
                   avg_dni_kwh_m2_day = EXCLUDED.avg_dni_kwh_m2_day,
                   avg_dhi_kwh_m2_day = EXCLUDED.avg_dhi_kwh_m2_day,
                   optimal_tilt_degrees = EXCLUDED.optimal_tilt_degrees,
                   annual_yield_kwh_kwp = EXCLUDED.annual_yield_kwh_kwp"#,
        )
        .bind(muni_id)
        .bind(ghi)
        .bind(dni)
        .bind(dhi)
        .bind(tilt)
        .bind(annual_yield)
        .execute(pool)
        .await;

        match result {
            Ok(_) => count += 1,
            Err(e) => warn!(municipality_id = muni_id, error = %e, "Failed to insert solar potential"),
        }
    }

    info!(count, "INMET solar potential ingestion complete");
    Ok(count)
}

/// Parse INMET bulk weather station CSV for GHI data.
/// INMET provides hourly data in format: DATE;HOUR;...;RADIACAO_GLOBAL_Wm2;...
/// This function would be used when actual INMET ZIP files are available.
pub async fn ingest_from_inmet_csv(pool: &PgPool, csv_data: &[u8]) -> Result<usize> {
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b';')
        .flexible(true)
        .has_headers(true)
        .from_reader(csv_data);

    let headers = reader.headers()?.clone();
    let idx = |name: &str| headers.iter().position(|h| h.trim().eq_ignore_ascii_case(name));

    let idx_station = idx("CODIGO_ESTACAO").or_else(|| idx("CD_ESTACAO"));
    let idx_lat = idx("LATITUDE");
    let idx_lon = idx("LONGITUDE");
    let idx_radiation = idx("RADIACAO GLOBAL (Kj/m2)")
        .or_else(|| idx("RADIACAO_GLOBAL_KJm2"))
        .or_else(|| idx("radiacao_global"));

    let mut station_radiation: HashMap<String, Vec<f64>> = HashMap::new();
    let mut station_coords: HashMap<String, (f64, f64)> = HashMap::new();

    for result in reader.records() {
        let row = match result {
            Ok(r) => r,
            Err(_) => continue,
        };

        let get = |i: Option<usize>| -> Option<String> {
            i.and_then(|idx| row.get(idx)).map(|s| s.trim().to_string())
        };

        let station = match get(idx_station) {
            Some(s) if !s.is_empty() => s,
            _ => continue,
        };

        if let (Some(lat_s), Some(lon_s)) = (get(idx_lat), get(idx_lon)) {
            if let (Ok(lat), Ok(lon)) = (
                normalize_brazilian_decimal(&lat_s).parse::<f64>(),
                normalize_brazilian_decimal(&lon_s).parse::<f64>(),
            ) {
                station_coords.insert(station.clone(), (lat, lon));
            }
        }

        if let Some(rad_s) = get(idx_radiation) {
            if let Ok(rad) = normalize_brazilian_decimal(&rad_s).parse::<f64>() {
                if rad >= 0.0 {
                    // Convert kJ/m2 to kWh/m2 (divide by 3600)
                    station_radiation
                        .entry(station)
                        .or_default()
                        .push(rad / 3600.0);
                }
            }
        }
    }

    info!(stations = station_radiation.len(), "Parsed INMET station data");

    // For each station, compute daily GHI average and find nearest municipality
    let mut count = 0usize;

    for (station, values) in &station_radiation {
        if values.is_empty() {
            continue;
        }

        // Daily GHI = sum of hourly values (each value is hourly Wh/m2)
        // We have kWh/m2 per hour, so daily = sum of ~12 daylight hours
        let avg_daily_ghi: f64 = values.iter().sum::<f64>() / (values.len() as f64 / 24.0).max(1.0);

        let coords = station_coords.get(station.as_str());
        if let Some(&(lat, lon)) = coords {
            // Find nearest municipality
            let nearest: Option<(i32,)> = sqlx::query_as(
                r#"SELECT id FROM shared.municipalities
                   WHERE latitude IS NOT NULL AND longitude IS NOT NULL
                   ORDER BY (latitude - $1)*(latitude - $1) + (longitude - $2)*(longitude - $2)
                   LIMIT 1"#,
            )
            .bind(lat)
            .bind(lon)
            .fetch_optional(pool)
            .await?;

            if let Some((muni_id,)) = nearest {
                let annual_yield = avg_daily_ghi * 365.0 * 0.80; // PR = 0.80

                let result = sqlx::query(
                    r#"INSERT INTO centelha.solar_potential
                       (municipality_id, avg_ghi_kwh_m2_day, annual_yield_kwh_kwp, source)
                       VALUES ($1, $2, $3, 'inmet')
                       ON CONFLICT (municipality_id) DO UPDATE SET
                           avg_ghi_kwh_m2_day = EXCLUDED.avg_ghi_kwh_m2_day,
                           annual_yield_kwh_kwp = EXCLUDED.annual_yield_kwh_kwp,
                           source = 'inmet'"#,
                )
                .bind(muni_id)
                .bind(avg_daily_ghi)
                .bind(annual_yield)
                .execute(pool)
                .await;

                match result {
                    Ok(_) => count += 1,
                    Err(e) => warn!(station, error = %e, "Failed to upsert solar from INMET"),
                }
            }
        }
    }

    info!(count, "INMET station-based solar ingestion complete");
    Ok(count)
}
