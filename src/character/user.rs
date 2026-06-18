use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub enum Stats {
    Strength,
    Agility,
    Intelligence,
    Charisma,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Health {
    current: u32,
    max: u32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Mana {
    current: u32,
    max: u32,
}

pub struct Weapon {
    weapon_type: Weapon_enum,
    name: String,
    damage: u32,
    durability: u32,
}


#[derive(Debug, Deserialize, Serialize)]
pub enum Weapon_enum {
    Fist,
    Sword,
    Bow,
    Staff,
    Dagger,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct User {
    pub name: String,
    pub age: i32,
    pub title: String,
    weapon: Weapon_enum,
    stats: Vec<Stats>,
    health: Health,
    mana: Mana,
    allies: Vec<String>,
}

impl User {
    pub fn new(name: String, age: i32, title: String) -> Self {
        Self {
            name,
            age,
            title,
            weapon: Weapon_enum::Fist,
            stats: vec![Stats::Strength, Stats::Agility],
            health: Health { current: 100, max: 100 },
            mana: Mana { current: 50, max: 50 },
            allies: vec!["None".to_string()],
        }
    }
    
    pub fn display(&self) {
        println!("User: {}", self.name);
        println!("Title: {}", self.title);
        println!("Age: {}", self.age);
        println!("Weapon: {:?}", self.weapon);
        println!("Health: {}/{}", self.health.current, self.health.max);
        println!("Mana: {}/{}", self.mana.current, self.mana.max);
        println!("Stats: {:?}", self.stats);
        println!("Allies: {:?}", self.allies);
    }
}
