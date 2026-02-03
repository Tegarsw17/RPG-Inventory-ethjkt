// TODO 1: Definisi enum HeroStatus
enum HeroStatus {
    // Isi dengan: Idle, Fighting, Dead
    Idle,
    Fighting,
    Dead,
}

// TODO 2: Definisi struct Hero
struct Hero {
    name: String,
    level: u32,
    health: u32,
    max_health: u32,
    mana: u32,
    max_mana: u32,
    status: HeroStatus,
}

impl Hero {
    // TODO 3: Constructor untuk membuat Hero baru
    fn new(name: String, level: u32) -> Hero {
        let max_hp = level * 50;
        let max_mp = level * 20;

        Hero {
            name,
            level,
            health: max_hp,
            max_health: max_hp,
            mana: max_mp,
            max_mana: max_mp,
            status: HeroStatus::Idle,
        }
    }

    // TODO 4: Method attack - return damage
    fn attack(&self) -> u32 {
        // return damage = level * 10
        // Print "{name} menyerang dengan damage {damage}!"
        let damage = self.level*10;
        println!("{} menyerang dengan damage {}!",self.name,damage);
        damage
    }

    // TODO 5: Method take_damage - terima damage
    fn take_damage(&mut self, damage: u32) -> Result<(), String> {
        // Jika damage >= health:
        //   - Set health = 0
        //   - Set status = Dead
        //   - Return Err("Hero mati!")
        // Else:
        //   - Kurangi health dengan damage
        //   - Return Ok(())
        if damage >= self.health{
            self.health = 0;
            self.status = HeroStatus::Dead;
            Err("Hero mati!".to_string())
        } else{
            self.health -= damage;
            Ok(())
        }
    }

    // TODO 6: Method heal - sembuhkan HP
    fn heal(&mut self, amount: u32) {
        // Tambah health (maksimal = max_health)
        // Print "{name} heal sebesar {amount}. HP: {health}/{max_health}"
        self.health = std::cmp::min(self.health + amount, self.max_health);
        println!("{} heal sebesar {}. HP: {}/{}", self.name, amount, self.health, self.max_health);
    }

    // TODO 7: Method is_alive - cek masih hidup
    fn is_alive(&self) -> bool {
        // Return true jika health > 0
        self.health>0
    }
}

// TODO 8: Fungsi main untuk battle simulation
fn main() {
    println!("=== RPG BATTLE SYSTEM ===\n");

    // Buat 2 hero
    let mut hero1 = Hero::new(String::from("Warrior Budi"), 5);
    let mut hero2 = Hero::new(String::from("Mage Ani"), 4);

    // Battle loop
    let mut turn = 1;

    while hero1.is_alive() && hero2.is_alive() {
        println!("--- Turn {} ---", turn);

        // Hero1 menyerang Hero2
        let damage = hero1.attack();
        match hero2.take_damage(damage) {
            Ok(()) => println!("{} HP: {}", hero2.name, hero2.health),
            Err(e) => {
                println!("{}", e);
                break;
            }
        }

        // Cek apakah hero2 mati
        if !hero2.is_alive() {
            break;
        }

        // Hero2 menyerang Hero1
        let damage = hero2.attack();
        match hero1.take_damage(damage) {
            Ok(()) => println!("{} HP: {}", hero1.name, hero1.health),
            Err(e) => {
                println!("{}", e);
                break;
            }
        }

        turn += 1;
        println!();
    }

    // Umumkan pemenang
    println!("\n=== BATTLE END ===");
    if hero1.is_alive() {
        println!("Pemenang: {}", hero1.name);
    } else {
        println!("Pemenang: {}", hero2.name);
    }
}