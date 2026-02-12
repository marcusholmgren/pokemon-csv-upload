use ksuid::Ksuid;
use sqlx::PgPool;
use std::fmt;

/// Represents a row in the pokemon table.
#[derive(Debug)]
pub struct PokemonTableRow {
    /// The unique identifier for the Pokemon.
    pub id: PokemonId,
    /// The name of the Pokemon.
    pub name: String,
    /// The URL-friendly slug of the Pokemon's name.
    pub slug: String,
    /// The Pokedex identifier.
    pub pokedex_id: i16,
    // abilities: Vec<String>,
    // typing: Vec<String>,
    /// Hit Points.
    pub hp: i16,
    /// Attack stat.
    pub attack: i16,
    /// Defense stat.
    pub defense: i16,
    /// Special Attack stat.
    pub special_attack: i16,
    /// Special Defense stat.
    pub special_defense: i16,
    /// Speed stat.
    pub speed: i16,
    /// Height in decimetres.
    pub height: i16,
    /// Weight in hectograms.
    pub weight: i16,
    /// Generation number.
    pub generation: i16,
    /// Female rate.
    pub female_rate: Option<f32>,
    /// Is the Pokemon genderless?
    pub genderless: bool,
    /// Is the Pokemon legendary or mythical?
    pub legendary_or_mythical: bool,
    /// Is this the default form?
    pub is_default: bool,
    /// Are forms switchable?
    pub forms_switchable: bool,
    /// Base experience yield.
    pub base_experience: i16,
    /// Capture rate.
    pub capture_rate: i16,
    // egg_groups: Vec<String>,
    /// Base happiness.
    pub base_happiness: i16,
    // evolves_from: Option<String>,
    /// Primary color.
    pub primary_color: String,
    /// Number of Pokemon with this typing.
    pub number_pokemon_with_typing: f32,
    /// Effectiveness of Normal attacks against this Pokemon.
    pub normal_attack_effectiveness: f32,
    /// Effectiveness of Fire attacks against this Pokemon.
    pub fire_attack_effectiveness: f32,
    /// Effectiveness of Water attacks against this Pokemon.
    pub water_attack_effectiveness: f32,
    /// Effectiveness of Electric attacks against this Pokemon.
    pub electric_attack_effectiveness: f32,
    /// Effectiveness of Grass attacks against this Pokemon.
    pub grass_attack_effectiveness: f32,
    /// Effectiveness of Ice attacks against this Pokemon.
    pub ice_attack_effectiveness: f32,
    /// Effectiveness of Fighting attacks against this Pokemon.
    pub fighting_attack_effectiveness: f32,
    /// Effectiveness of Poison attacks against this Pokemon.
    pub poison_attack_effectiveness: f32,
    /// Effectiveness of Ground attacks against this Pokemon.
    pub ground_attack_effectiveness: f32,
    /// Effectiveness of Fly attacks against this Pokemon.
    pub fly_attack_effectiveness: f32,
    /// Effectiveness of Psychic attacks against this Pokemon.
    pub psychic_attack_effectiveness: f32,
    /// Effectiveness of Bug attacks against this Pokemon.
    pub bug_attack_effectiveness: f32,
    /// Effectiveness of Rock attacks against this Pokemon.
    pub rock_attack_effectiveness: f32,
    /// Effectiveness of Ghost attacks against this Pokemon.
    pub ghost_attack_effectiveness: f32,
    /// Effectiveness of Dragon attacks against this Pokemon.
    pub dragon_attack_effectiveness: f32,
    /// Effectiveness of Dark attacks against this Pokemon.
    pub dark_attack_effectiveness: f32,
    /// Effectiveness of Steel attacks against this Pokemon.
    pub steel_attack_effectiveness: f32,
    /// Effectiveness of Fairy attacks against this Pokemon.
    pub fairy_attack_effectiveness: f32,
}

/// A unique identifier for a Pokemon, wrapping a Ksuid.
pub struct PokemonId(Ksuid);

impl PokemonId {
    /// Creates a new [`PokemonId`].
    pub fn new() -> Self {
        PokemonId(Ksuid::generate())
    }

    /// Converts the PokemonId into a byte vector.
    pub fn into_bytes(&self) -> Vec<u8> {
        self.0.to_base62().into_bytes()
    }
}

impl fmt::Debug for PokemonId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("PokemonId")
            .field(&self.0.to_base62())
            .finish()
    }
}

/// Inserts a Pokemon row into the database.
///
/// # Arguments
///
/// * `pool` - The database connection pool.
/// * `PokemonTableRow` - The Pokemon data to insert.
///
/// # Returns
///
/// * `Result<sqlx::postgres::PgQueryResult, sqlx::Error>` - The result of the query execution.
pub async fn insert_pokemon(
    pool: &PgPool,
    PokemonTableRow {
        id,
        slug,
        name,
        pokedex_id,
        hp,
        attack,
        defense,
        special_attack,
        special_defense,
        speed,
        height,
        weight,
        generation,
        female_rate,
        genderless,
        legendary_or_mythical,
        is_default,
        forms_switchable,
        base_experience,
        capture_rate,
        base_happiness,
        primary_color,
        number_pokemon_with_typing,
        normal_attack_effectiveness,
        fire_attack_effectiveness,
        water_attack_effectiveness,
        electric_attack_effectiveness,
        grass_attack_effectiveness,
        ice_attack_effectiveness,
        fighting_attack_effectiveness,
        poison_attack_effectiveness,
        ground_attack_effectiveness,
        fly_attack_effectiveness,
        psychic_attack_effectiveness,
        bug_attack_effectiveness,
        rock_attack_effectiveness,
        ghost_attack_effectiveness,
        dragon_attack_effectiveness,
        dark_attack_effectiveness,
        steel_attack_effectiveness,
        fairy_attack_effectiveness,
    }: &PokemonTableRow,
) -> Result<sqlx::postgres::PgQueryResult, sqlx::Error> {
    sqlx::query!(
        r#"
        insert into pokemon (id, slug, name, pokedex_id, hp, attack, defense, special_attack, special_defense, speed,
                                    height, weight, generation, female_rate, genderless, legendary_or_mythical, is_default,
                                    forms_switchable, base_experience, capture_rate, base_happiness, primary_color,
                                    number_pokemon_with_typing, normal_attack_effectiveness, fire_attack_effectiveness,
                                    water_attack_effectiveness, electric_attack_effectiveness, grass_attack_effectiveness,
                                    ice_attack_effectiveness, fighting_attack_effectiveness, poison_attack_effectiveness,
                                    ground_attack_effectiveness, fly_attack_effectiveness, psychic_attack_effectiveness,
                                    bug_attack_effectiveness, rock_attack_effectiveness, ghost_attack_effectiveness,
                                    dragon_attack_effectiveness, dark_attack_effectiveness, steel_attack_effectiveness,
                                    fairy_attack_effectiveness)
    VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22, $23, $24, $25, $26, $27, $28, $29, $30, $31, $32, $33, $34, $35, $36, $37, $38, $39, $40, $41);
        "#,
        id.into_bytes(),
        slug,
        name,
        pokedex_id,
        hp,
        attack,
        defense,
        special_attack,
        special_defense,
        speed,
        height,
        weight,
        generation,
        female_rate.unwrap_or(0.0),
        genderless,
        legendary_or_mythical,
        is_default,
        forms_switchable,
        base_experience,
        capture_rate,
        base_happiness,
        primary_color,
        number_pokemon_with_typing,
        normal_attack_effectiveness,
        fire_attack_effectiveness,
        water_attack_effectiveness,
        electric_attack_effectiveness,
        grass_attack_effectiveness,
        ice_attack_effectiveness,
        fighting_attack_effectiveness,
        poison_attack_effectiveness,
        ground_attack_effectiveness,
        fly_attack_effectiveness,
        psychic_attack_effectiveness,
        bug_attack_effectiveness,
        rock_attack_effectiveness,
        ghost_attack_effectiveness,
        dragon_attack_effectiveness,
        dark_attack_effectiveness,
        steel_attack_effectiveness,
        fairy_attack_effectiveness,
    )
    .execute(pool)
    .await
}

/// Inserts an ability for a Pokemon.
///
/// # Arguments
///
/// * `pool` - The database connection pool.
/// * `pokemon_id` - The ID of the Pokemon.
/// * `ability` - The name of the ability.
pub async fn insert_abilities(
    pool: &PgPool,
    pokemon_id: &PokemonId,
    ability: &String,
) -> Result<sqlx::postgres::PgQueryResult, sqlx::Error> {
    sqlx::query!(
        r#"
        insert into abilities (id, pokemon_id, ability)
        VALUES ($1, $2, $3)
        "#,
        PokemonId::new().into_bytes(),
        pokemon_id.into_bytes(),
        ability,
    )
    .execute(pool)
    .await
}

/// Inserts an egg group for a Pokemon.
///
/// # Arguments
///
/// * `pool` - The database connection pool.
/// * `pokemon_id` - The ID of the Pokemon.
/// * `egg_group` - The name of the egg group.
pub async fn insert_egg_groups(
    pool: &PgPool,
    pokemon_id: &PokemonId,
    egg_group: &String,
) -> Result<sqlx::postgres::PgQueryResult, sqlx::Error> {
    sqlx::query!(
        r#"
        insert into egg_groups (id, pokemon_id, egg_group)
        VALUES ($1, $2, $3)
        "#,
        PokemonId::new().into_bytes(),
        pokemon_id.into_bytes(),
        egg_group,
    )
    .execute(pool)
    .await
}

/// Inserts a typing for a Pokemon.
///
/// # Arguments
///
/// * `pool` - The database connection pool.
/// * `pokemon_id` - The ID of the Pokemon.
/// * `typing` - The typing string.
pub async fn insert_typing(
    pool: &PgPool,
    pokemon_id: &PokemonId,
    typing: &String,
) -> Result<sqlx::postgres::PgQueryResult, sqlx::Error> {
    sqlx::query!(
        r#"
        insert into typing (id, pokemon_id, typing)
        VALUES ($1, $2, $3)
        "#,
        PokemonId::new().into_bytes(),
        pokemon_id.into_bytes(),
        typing,
    )
    .execute(pool)
    .await
}

/// Inserts an evolution record for a Pokemon.
///
/// # Arguments
///
/// * `pool` - The database connection pool.
/// * `pokemon_id` - The ID of the Pokemon that evolves.
/// * `evolves_from` - The ID of the Pokemon it evolves from.
pub async fn insert_evolutions(
    pool: &PgPool,
    pokemon_id: &PokemonId,
    evolves_from: &PokemonId,
) -> Result<sqlx::postgres::PgQueryResult, sqlx::Error> {
    sqlx::query!(
        r#"
        insert into evolutions (id, pokemon_id, evolves_from)
        VALUES ($1, $2, $3)
        "#,
        PokemonId::new().into_bytes(),
        pokemon_id.into_bytes(),
        evolves_from.into_bytes(),
    )
    .execute(pool)
    .await
}
