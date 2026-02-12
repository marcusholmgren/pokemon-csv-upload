use crate::db::{PokemonId, PokemonTableRow};
use inflector::Inflector;
use serde::{Deserialize, de};

/// Represents a record in the Pokemon CSV file.
#[derive(Clone, Debug, Deserialize)]
pub struct PokemonCsv {
    /// The name of the Pokemon.
    pub name: String,
    /// The Pokedex identifier.
    pub pokedex_id: u16,
    /// A list of abilities, comma-separated in the CSV.
    #[serde(deserialize_with = "from_comma_separated")]
    pub abilities: Vec<String>,
    /// A list of types, comma-separated in the CSV.
    #[serde(deserialize_with = "from_comma_separated")]
    pub typing: Vec<String>,
    /// Hit Points.
    pub hp: u8,
    /// Attack stat.
    pub attack: u8,
    /// Defense stat.
    pub defense: u8,
    /// Special Attack stat.
    pub special_attack: u8,
    /// Special Defense stat.
    pub special_defense: u8,
    /// Speed stat.
    pub speed: u8,
    /// Height in decimetres.
    pub height: u16,
    /// Weight in hectograms.
    pub weight: u16,
    /// Generation number.
    pub generation: u8,
    /// Female rate.
    pub female_rate: Option<f32>,
    /// Is the Pokemon genderless?
    #[serde(deserialize_with = "from_capital_bool")]
    pub genderless: bool,
    /// Is the Pokemon legendary or mythical?
    #[serde(
        rename(deserialize = "legendary/mythical"),
        deserialize_with = "from_capital_bool"
    )]
    pub is_legendary_or_mythical: bool,
    /// Is this the default form?
    #[serde(deserialize_with = "from_capital_bool")]
    pub is_default: bool,
    /// Are forms switchable?
    #[serde(deserialize_with = "from_capital_bool")]
    pub forms_switchable: bool,
    /// Base experience yield.
    pub base_experience: u16,
    /// Capture rate.
    pub capture_rate: u8,
    /// Egg groups, comma-separated in the CSV.
    #[serde(deserialize_with = "from_comma_separated")]
    pub egg_groups: Vec<String>,
    /// Base happiness.
    pub base_happiness: u8,
    /// Name of the Pokemon this one evolves from.
    pub evolves_from: Option<String>,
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

impl From<PokemonCsv> for PokemonTableRow {
    /// Converts a `PokemonCsv` record into a `PokemonTableRow`.
    ///
    /// This conversion generates a new `PokemonId` and creates a slug from the name.
    fn from(
        PokemonCsv {
            name,
            pokedex_id,
            abilities: _,
            typing: _,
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
            is_legendary_or_mythical,
            is_default,
            forms_switchable,
            base_experience,
            capture_rate,
            egg_groups: _,
            base_happiness,
            evolves_from: _,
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
        }: PokemonCsv,
    ) -> Self {
        let id = PokemonId::new();
        let slug = name.to_kebab_case();
        PokemonTableRow {
            id,
            slug,
            name,
            pokedex_id: pokedex_id as i16,
            hp: hp.into(),
            attack: attack.into(),
            defense: defense.into(),
            special_attack: special_attack.into(),
            special_defense: special_defense.into(),
            speed: speed.into(),
            height: height as i16,
            weight: weight as i16,
            generation: generation.into(),
            female_rate,
            genderless,
            legendary_or_mythical: is_legendary_or_mythical,
            is_default,
            forms_switchable,
            base_experience: base_experience as i16,
            capture_rate: capture_rate.into(),
            base_happiness: base_happiness.into(),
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
        }
    }
}

/// Custom deserializer for boolean values represented as "True" or "False" strings.
fn from_capital_bool<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: de::Deserializer<'de>,
{
    let s: &str = de::Deserialize::deserialize(deserializer)?;

    match s {
        "True" => Ok(true),
        "False" => Ok(false),
        _ => Err(de::Error::custom("not a boolean!")),
    }
}

/// Custom deserializer for comma-separated strings into a vector of strings.
fn from_comma_separated<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: de::Deserializer<'de>,
{
    let s: &str = de::Deserialize::deserialize(deserializer)?;

    Ok(s.split(", ")
        .filter(|v| !v.is_empty())
        .map(|v| v.to_string())
        .collect())
}
