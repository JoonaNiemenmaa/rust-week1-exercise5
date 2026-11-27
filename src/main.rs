use rand::RngExt;
use std::io;

fn receive_player_attack_dmg() -> f32 {
    let mut random = rand::rng();
    random.random_range(12.5..=20.0)
}

fn receive_defense_multiplier() -> f32 {
    let mut random = rand::rng();
    1.0 / random.random_range(2.0..=4.0)
}

fn receive_boss_attack_dmg() -> f32 {
    let mut random = rand::rng();
    random.random_range(5.0..=25.0)
}

fn main() {
    let mut player_hp = 100.0;
    let mut boss_hp = 150.0;
    let mut potions = 3;

    loop {
        println!("| Your HP - {player_hp} | Boss HP - {boss_hp} |");
        println!("| 1) Attack | 2) Defend | 3) Heal |");

        let mut buf = String::new();

        io::stdin().read_line(&mut buf).expect("Error");

        let mut dmg_taken = receive_boss_attack_dmg();

        match buf.trim() {
            "1" => {
                let dmg_dealt = receive_player_attack_dmg();
                println!("Your attack deals {dmg_dealt} amount of damage.");
                boss_hp -= dmg_dealt;

                if boss_hp < 0.0 {
                    println!("You have claimed VICTORY!");
                    break;
                };
            }
            "2" => dmg_taken *= receive_defence_multiplier(),
            "3" => {
                if potions > 0 {
                    player_hp += 25.0;
                    potions -= 1;
                }
            }
            _ => {}
        }

        println!("You take {dmg_taken} damage.");
        player_hp -= dmg_taken;

        if player_hp < 0.0 {
            println!("You have been defeated!");
            break;
        };
    }
}
