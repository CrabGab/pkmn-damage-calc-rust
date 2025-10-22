use wasm_bindgen::prelude::*;

// A new struct to hold the components of a single stat.
#[wasm_bindgen]
#[derive(Clone, Copy, Debug)]
pub struct Stat {
    pub base: u32,
    pub ev: u32,
    pub iv: u32,
}

#[wasm_bindgen]
impl Stat {
    #[wasm_bindgen(constructor)]
    pub fn new(base: u32, ev: u32, iv: u32) -> Stat {
        Stat { base, ev, iv }
    }
}

#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Normal, Fire, Water, Grass, Electric, Ice, Fighting, Poison, Ground, 
    Flying, Psychic, Bug, Rock, Ghost, Dragon, Dark, Steel, Fairy,
}

#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveCategory {
    Physical,
    Special,
}

// The Pokemon struct is now composed of individual Stat structs.
#[wasm_bindgen]
#[derive(Clone, Copy, Debug)]
pub struct Pokemon {
    pub level: u32,
    pub hp: Stat,
    pub attack: Stat,
    pub defense: Stat,
    pub sp_attack: Stat,
    pub sp_defense: Stat,
    pub speed: Stat,
    pub type1: Type,
    pub type2: Option<Type>,
}

#[wasm_bindgen]
impl Pokemon {
    #[wasm_bindgen(constructor)]
    pub fn new(level: u32, hp: Stat, attack: Stat, defense: Stat, sp_attack: Stat, sp_defense: Stat, speed: Stat, type1: Type, type2: Option<Type>) -> Pokemon {
        Pokemon {
            level, hp, attack, defense, sp_attack, sp_defense, speed, type1, type2,
        }
    }
}

#[wasm_bindgen]
#[derive(Clone, Copy, Debug)]
pub struct Move {
    pub power: u32,
    pub move_type: Type,
    pub category: MoveCategory,
}

#[wasm_bindgen]
impl Move {
    #[wasm_bindgen(constructor)]
    pub fn new(power: u32, move_type: Type, category: MoveCategory) -> Move {
        Move { power, move_type, category }
    }
}

// Helper function to calculate the final stat value from Base, EV, and IV.
fn calculate_actual_stat(stat: &Stat, level: u32) -> f32 {
    let ev_bonus = stat.ev as f32 / 4.0;
    let base_iv_ev = (2.0 * stat.base as f32 + stat.iv as f32 + ev_bonus) * level as f32 / 100.0;
    (base_iv_ev + 5.0).floor()
}

#[wasm_bindgen]
pub fn calculate_damage(attacker: &Pokemon, defender: &Pokemon, used_move: &Move, is_critical: bool) -> f32 {
    let attack_stat = if used_move.category == MoveCategory::Physical { attacker.attack } else { attacker.sp_attack };
    let defense_stat = if used_move.category == MoveCategory::Physical { defender.defense } else { defender.sp_defense };

    let attack = calculate_actual_stat(&attack_stat, attacker.level);
    let defense = calculate_actual_stat(&defense_stat, defender.level);

    let base_damage = ((((2.0 * attacker.level as f32 / 5.0) + 2.0) * used_move.power as f32 * (attack / defense)) / 50.0) + 2.0;

    let stab_bonus = if used_move.move_type == attacker.type1 || Some(used_move.move_type) == attacker.type2 { 1.5 } else { 1.0 };
    let crit_modifier = if is_critical { 1.5 } else { 1.0 };
    let type_effectiveness = get_effectiveness(used_move.move_type, defender.type1, defender.type2);
    let modifier = stab_bonus * type_effectiveness * crit_modifier;

    (base_damage * modifier).floor()
}

fn get_effectiveness(move_type: Type, target_type1: Type, target_type2: Option<Type>) -> f32 {
    let eff1 = get_single_effectiveness(move_type, target_type1);
    if let Some(t2) = target_type2 {
        eff1 * get_single_effectiveness(move_type, t2)
    } else {
        eff1
    }
}

fn get_single_effectiveness(move_type: Type, target_type: Type) -> f32 {
    match (move_type, target_type) {
        // ... full type chart ...
        (Type::Normal, Type::Rock) => 0.5,
        (Type::Normal, Type::Steel) => 0.5,
        (Type::Normal, Type::Ghost) => 0.0,
        (Type::Fire, Type::Fire) => 0.5,
        (Type::Fire, Type::Water) => 0.5,
        (Type::Fire, Type::Rock) => 0.5,
        (Type::Fire, Type::Dragon) => 0.5,
        (Type::Fire, Type::Grass) => 2.0,
        (Type::Fire, Type::Ice) => 2.0,
        (Type::Fire, Type::Bug) => 2.0,
        (Type::Fire, Type::Steel) => 2.0,
        (Type::Water, Type::Water) => 0.5,
        (Type::Water, Type::Grass) => 0.5,
        (Type::Water, Type::Dragon) => 0.5,
        (Type::Water, Type::Fire) => 2.0,
        (Type::Water, Type::Ground) => 2.0,
        (Type::Water, Type::Rock) => 2.0,
        (Type::Grass, Type::Fire) => 0.5,
        (Type::Grass, Type::Grass) => 0.5,
        (Type::Grass, Type::Poison) => 0.5,
        (Type::Grass, Type::Flying) => 0.5,
        (Type::Grass, Type::Bug) => 0.5,
        (Type::Grass, Type::Dragon) => 0.5,
        (Type::Grass, Type::Steel) => 0.5,
        (Type::Grass, Type::Water) => 2.0,
        (Type::Grass, Type::Ground) => 2.0,
        (Type::Grass, Type::Rock) => 2.0,
        (Type::Electric, Type::Grass) => 0.5,
        (Type::Electric, Type::Electric) => 0.5,
        (Type::Electric, Type::Dragon) => 0.5,
        (Type::Electric, Type::Water) => 2.0,
        (Type::Electric, Type::Flying) => 2.0,
        (Type::Electric, Type::Ground) => 0.0,
        (Type::Ice, Type::Fire) => 0.5,
        (Type::Ice, Type::Water) => 0.5,
        (Type::Ice, Type::Ice) => 0.5,
        (Type::Ice, Type::Steel) => 0.5,
        (Type::Ice, Type::Grass) => 2.0,
        (Type::Ice, Type::Ground) => 2.0,
        (Type::Ice, Type::Flying) => 2.0,
        (Type::Ice, Type::Dragon) => 2.0,
        (Type::Fighting, Type::Poison) => 0.5,
        (Type::Fighting, Type::Flying) => 0.5,
        (Type::Fighting, Type::Psychic) => 0.5,
        (Type::Fighting, Type::Bug) => 0.5,
        (Type::Fighting, Type::Fairy) => 0.5,
        (Type::Fighting, Type::Normal) => 2.0,
        (Type::Fighting, Type::Ice) => 2.0,
        (Type::Fighting, Type::Rock) => 2.0,
        (Type::Fighting, Type::Dark) => 2.0,
        (Type::Fighting, Type::Steel) => 2.0,
        (Type::Fighting, Type::Ghost) => 0.0,
        (Type::Poison, Type::Poison) => 0.5,
        (Type::Poison, Type::Ground) => 0.5,
        (Type::Poison, Type::Rock) => 0.5,
        (Type::Poison, Type::Ghost) => 0.5,
        (Type::Poison, Type::Grass) => 2.0,
        (Type::Poison, Type::Fairy) => 2.0,
        (Type::Poison, Type::Steel) => 0.0,
        (Type::Ground, Type::Grass) => 0.5,
        (Type::Ground, Type::Bug) => 0.5,
        (Type::Ground, Type::Fire) => 2.0,
        (Type::Ground, Type::Electric) => 2.0,
        (Type::Ground, Type::Poison) => 2.0,
        (Type::Ground, Type::Rock) => 2.0,
        (Type::Ground, Type::Steel) => 2.0,
        (Type::Ground, Type::Flying) => 0.0,
        (Type::Flying, Type::Electric) => 0.5,
        (Type::Flying, Type::Rock) => 0.5,
        (Type::Flying, Type::Steel) => 0.5,
        (Type::Flying, Type::Grass) => 2.0,
        (Type::Flying, Type::Fighting) => 2.0,
        (Type::Flying, Type::Bug) => 2.0,
        (Type::Psychic, Type::Psychic) => 0.5,
        (Type::Psychic, Type::Steel) => 0.5,
        (Type::Psychic, Type::Fighting) => 2.0,
        (Type::Psychic, Type::Poison) => 2.0,
        (Type::Psychic, Type::Dark) => 0.0,
        (Type::Bug, Type::Fire) => 0.5,
        (Type::Bug, Type::Fighting) => 0.5,
        (Type::Bug, Type::Poison) => 0.5,
        (Type::Bug, Type::Flying) => 0.5,
        (Type::Bug, Type::Ghost) => 0.5,
        (Type::Bug, Type::Steel) => 0.5,
        (Type::Bug, Type::Fairy) => 0.5,
        (Type::Bug, Type::Grass) => 2.0,
        (Type::Bug, Type::Psychic) => 2.0,
        (Type::Bug, Type::Dark) => 2.0,
        (Type::Rock, Type::Fighting) => 0.5,
        (Type::Rock, Type::Ground) => 0.5,
        (Type::Rock, Type::Steel) => 0.5,
        (Type::Rock, Type::Fire) => 2.0,
        (Type::Rock, Type::Ice) => 2.0,
        (Type::Rock, Type::Flying) => 2.0,
        (Type::Rock, Type::Bug) => 2.0,
        (Type::Ghost, Type::Dark) => 0.5,
        (Type::Ghost, Type::Psychic) => 2.0,
        (Type::Ghost, Type::Ghost) => 2.0,
        (Type::Ghost, Type::Normal) => 0.0,
        (Type::Dragon, Type::Steel) => 0.5,
        (Type::Dragon, Type::Dragon) => 2.0,
        (Type::Dragon, Type::Fairy) => 0.0,
        (Type::Dark, Type::Fighting) => 0.5,
        (Type::Dark, Type::Dark) => 0.5,
        (Type::Dark, Type::Fairy) => 0.5,
        (Type::Dark, Type::Psychic) => 2.0,
        (Type::Dark, Type::Ghost) => 2.0,
        (Type::Steel, Type::Fire) => 0.5,
        (Type::Steel, Type::Water) => 0.5,
        (Type::Steel, Type::Electric) => 0.5,
        (Type::Steel, Type::Steel) => 0.5,
        (Type::Steel, Type::Ice) => 2.0,
        (Type::Steel, Type::Rock) => 2.0,
        (Type::Steel, Type::Fairy) => 2.0,
        (Type::Fairy, Type::Fire) => 0.5,
        (Type::Fairy, Type::Poison) => 0.5,
        (Type::Fairy, Type::Steel) => 0.5,
        (Type::Fairy, Type::Fighting) => 2.0,
        (Type::Fairy, Type::Dragon) => 2.0,
        (Type::Fairy, Type::Dark) => 2.0,
        _ => 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_charizard_vs_venusaur() {
        // Base Stats
        let charizard_spa = Stat::new(109, 0, 31);
        let venusaur_spd = Stat::new(100, 0, 31);
        let empty_stat = Stat::new(0, 0, 0); // For stats we don't care about in this calc

        // Create Pokémon
        let charizard = Pokemon::new(50, empty_stat, empty_stat, empty_stat, charizard_spa, empty_stat, empty_stat, Type::Fire, Some(Type::Flying));
        let venusaur = Pokemon::new(50, empty_stat, empty_stat, empty_stat, empty_stat, venusaur_spd, empty_stat, Type::Grass, Some(Type::Poison));
        
        // Create Move
        let flamethrower = Move::new(90, Type::Fire, MoveCategory::Special);

        // Calculate Damage
        let damage = calculate_damage(&charizard, &venusaur, &flamethrower, false);

        // With new stat formula, final SpA is 129, final SpD is 120.
        // Final damage is floor( (base) * 1.5 * 2.0 ) = 133
        assert_eq!(damage, 133.0);
    }

    #[test]
    fn test_immunity() {
        let empty_stat = Stat::new(0, 0, 0);
        let attacker = Pokemon::new(50, empty_stat, Stat::new(100,0,0), empty_stat, empty_stat, empty_stat, empty_stat, Type::Ground, None);
        let defender = Pokemon::new(50, empty_stat, empty_stat, Stat::new(100,0,0), empty_stat, empty_stat, empty_stat, Type::Flying, None);
        let used_move = Move::new(90, Type::Ground, MoveCategory::Physical);

        let damage = calculate_damage(&attacker, &defender, &used_move, false);
        assert_eq!(damage, 0.0);
    }

    #[test]
    fn test_quad_weakness() {
        let spa = Stat::new(100, 0, 31);
        let spd = Stat::new(100, 0, 31);
        let empty_stat = Stat::new(0, 0, 0);

        let attacker = Pokemon::new(50, empty_stat, empty_stat, empty_stat, spa, empty_stat, empty_stat, Type::Ice, None);
        let defender = Pokemon::new(50, empty_stat, empty_stat, empty_stat, empty_stat, spd, empty_stat, Type::Dragon, Some(Type::Flying));
        let used_move = Move::new(90, Type::Ice, MoveCategory::Special);

        let damage = calculate_damage(&attacker, &defender, &used_move, false);
        
        // Attacker SpA = 120. Defender SpD = 120.
        // Base Damage = 41.6. Modifier = 1.5 (STAB) * 4.0 (Type) = 6.0
        // Final Damage = floor(41.6 * 6.0) = floor(249.6) = 249
        assert_eq!(damage, 249.0);
    }

    #[test]
    fn test_critical_hit_damage() {
        let charizard_spa = Stat::new(109, 0, 31);
        let venusaur_spd = Stat::new(100, 0, 31);
        let empty_stat = Stat::new(0, 0, 0);

        let charizard = Pokemon::new(50, empty_stat, empty_stat, empty_stat, charizard_spa, empty_stat, empty_stat, Type::Fire, Some(Type::Flying));
        let venusaur = Pokemon::new(50, empty_stat, empty_stat, empty_stat, empty_stat, venusaur_spd, empty_stat, Type::Grass, Some(Type::Poison));
        let flamethrower = Move::new(90, Type::Fire, MoveCategory::Special);

        let damage = calculate_damage(&charizard, &venusaur, &flamethrower, true);

        // Non-crit damage is 133. The full floating point value is ~133.71
        // Final Damage = floor(133.71 * 1.5) = floor(200.565) = 200
        assert_eq!(damage, 200.0);
    }
}
