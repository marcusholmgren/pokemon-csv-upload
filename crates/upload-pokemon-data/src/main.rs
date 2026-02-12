//! A binary to upload Pokemon data from a CSV file to a PostgreSQL database.
//!
//! This program reads a CSV file named `pokemon.csv` located in `crates/upload-pokemon-data/`,
//! processes each record, and inserts the Pokemon data, abilities, egg groups, and typing
//! information into the database. It also resolves and inserts evolution relationships.

mod db;
mod pokemon_csv;
use db::*;
use indicatif::ProgressIterator;
use pokemon_csv::*;
use sqlx::postgres::PgPoolOptions;
use std::{collections::HashMap, env};

/// The entry point of the application.
///
/// It performs the following steps:
/// 1. Connects to the PostgreSQL database using the `DATABASE_URL` environment variable.
/// 2. Reads the `pokemon.csv` file.
/// 3. Deserializes the CSV records into `PokemonCsv` structs.
/// 4. Iterates through the records to:
///    - Convert `PokemonCsv` to `PokemonTableRow`.
///    - Insert the Pokemon into the `pokemon` table.
///    - Insert associated abilities, egg groups, and types.
///    - Populate a map of Pokemon names to their IDs.
/// 5. Iterates through the records again to handle evolutions:
///    - Checks if a Pokemon evolves from another.
///    - Retrieves IDs for both the evolving Pokemon and its predecessor.
///    - Inserts the relationship into the `evolutions` table.
///
/// # Errors
///
/// Returns a `csv::Error` if there is an issue reading or parsing the CSV file.
/// Panics if the `DATABASE_URL` is not set or if database connection fails.
#[tokio::main]
async fn main() -> Result<(), csv::Error> {
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create pool");

    let mut pokemon_map: HashMap<String, PokemonId> = HashMap::new();

    let mut rdr = csv::Reader::from_path("./crates/upload-pokemon-data/pokemon.csv")?;
    let pokemon = rdr
        .deserialize()
        .collect::<Result<Vec<PokemonCsv>, csv::Error>>()?;
    for record in pokemon.clone().into_iter().progress() {
        let pokemon_row: PokemonTableRow = record.clone().into();
        insert_pokemon(&pool, &pokemon_row).await.unwrap();
        for ability in record.abilities.iter() {
            insert_abilities(&pool, &pokemon_row.id, ability)
                .await
                .unwrap();
        }
        for egg_group in record.egg_groups.iter() {
            insert_egg_groups(&pool, &pokemon_row.id, egg_group)
                .await
                .unwrap();
        }
        for typing in record.typing.iter() {
            insert_typing(&pool, &pokemon_row.id, typing).await.unwrap();
        }
        pokemon_map.insert(record.name.clone(), pokemon_row.id);
    }

    for pokemon in pokemon
        .into_iter()
        .progress()
        .filter(|pokemon| pokemon.evolves_from.is_some())
    {
        let name = pokemon
            .evolves_from
            .expect("Expected a value here since we just checked");
        let pokemon_id = pokemon_map.get(&pokemon.name);
        let evolves_from = pokemon_map.get(&name);
        if let (Some(pokemon_id), Some(evolves_from)) = (pokemon_id, evolves_from) {
            insert_evolutions(&pool, pokemon_id, evolves_from)
                .await
                .unwrap();
        }
    }
    Ok(())
}
