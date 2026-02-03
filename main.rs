use std::fmt;

#[derive(Debug, Clone, Copy)]
enum ItemType {
    Weapon,
    Armor,
    Potion,
}

impl fmt::Display for ItemType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ItemType::Weapon => write!(f, "Senjata"),
            ItemType::Armor => write!(f, "Armor"),
            ItemType::Potion => write!(f, "Potion"),
        }
    }
}

#[derive(Debug, Clone)]
struct Item {
    name: String,
    item_type: ItemType,
    value: u32,
}

impl fmt::Display for Item {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} (Tipe: {}, Nilai: {})", self.name, self.item_type, self.value)
    }
}

#[derive(Debug)]
struct Inventory {
    items: Vec<Item>,
    max_slots: usize,
}

impl Inventory {
    fn new(max_slots: usize) -> Self {
        Inventory {
            items: Vec::new(),
            max_slots,
        }
    }

    fn add_item(&mut self, item: &Item) -> Result<(), String> {
        if self.is_full() {
            Err("Inventory penuh!".to_string())
        } else {
            self.items.push(item.clone());
            Ok(())
        }
    }

    fn remove_item(&mut self, index: usize) -> Result<Item, String> {
        if index >= self.items.len() {
            Err(format!("Index {} tidak valid!", index))
        } else {
            Ok(self.items.remove(index))
        }
    }

    fn get_item(&self, index: usize) -> Option<&Item> {
        self.items.get(index)
    }

    fn is_full(&self) -> bool {
        self.items.len() >= self.max_slots
    }

    fn total_value(&self) -> u32 {
        self.items.iter().map(|item| item.value).sum()
    }
}

fn main() {
    println!("=== RPG INVENTORY SYSTEM ===\n");

    let mut inventory = Inventory::new(5);
    println!("Inventory dibuat dengan kapasitas: {} slot\n", inventory.max_slots);

    let item1 = Item { name: "Pedang Legendaris".to_string(), item_type: ItemType::Weapon, value: 100 };
    let item2 = Item { name: "Perisai Baja".to_string(), item_type: ItemType::Armor, value: 250 };
    let item3 = Item { name: "Potion HP Kecil".to_string(), item_type: ItemType::Potion, value: 50 };
    let item4 = Item { name: "Busur Panjang".to_string(), item_type: ItemType::Weapon, value: 150 };
    let item5 = Item { name: "Jubah Sihir".to_string(), item_type: ItemType::Armor, value: 75 };
    let items_to_add = vec![item1, item2, item3, item4, item5];

    println!("--- Menambahkan 5 item ---");
    for item in items_to_add.iter() {
        match inventory.add_item(item) { // Pass the reference
            Ok(_) => println!("Berhasil menambahkan: {}", item),
            Err(e) => println!("Gagal menambahkan item: {}", e),
        }
    }
    println!("\nIsi inventory saat ini:");
    print_inventory(&inventory);

    println!("\n--- Mencoba menambahkan item ke inventory penuh ---");
    let extra_item = Item { name: "Topi Keren".to_string(), item_type: ItemType::Armor, value: 25 };
    match inventory.add_item(&extra_item) {
        Ok(_) => println!("Berhasil menambahkan: {}", extra_item),
        Err(e) => println!("Error: {}", e),
    }

    println!("\n--- Menghapus item di index 2 ---");
    match inventory.remove_item(2) {
        Ok(removed_item) => println!("Berhasil menghapus: {}", removed_item),
        Err(e) => println!("Gagal menghapus: {}", e),
    }
    
    println!("\n--- Menghitung total nilai inventory ---");
    let total = inventory.total_value();
    println!("Total nilai semua item: {}", total);

    println!("\n--- Isi inventory akhir ---");
    print_inventory(&inventory);
}

fn print_inventory(inventory: &Inventory) {
    if inventory.items.is_empty() {
        println!("Inventory kosong.");
        return;
    }
    for (index, item) in inventory.items.iter().enumerate() {
        println!("[{}] {}", index, item);
    }
}