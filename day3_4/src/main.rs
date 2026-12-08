#[derive(Debug)]
enum QualityType {
    Machine { condition: String },
    Food { expired: bool },
}

fn num_to_grade(grade: u32) -> char {
    match grade {
        0..=50 => 'C',
        51..=79 => 'B',
        80..=100 => 'A',
        _ => '?',
    }
}

#[derive(Debug)]
struct Item {
    id: u32,
    name: String,
    grade: char,
    quality: QualityType,
}

fn main() {
    let id: u32 = 0;
    let name: String = String::from("Cake");
    let grade: char = num_to_grade(90);
    let quality: QualityType = QualityType::Food { expired: false };

    let item: Item = Item {
        id,
        name,
        grade,
        quality,
    };

    println!("{}", item.name);
}
