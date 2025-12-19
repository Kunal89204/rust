struct Person {
    name: String,
    age: u8,
}

fn main() {
    let mut p = Person {
        age: 20,
        name: String::from("Kunal Khandelwal"),
    };

    p.age = 21;

    let p2 = p;

    println!("{}\n{}", p2.age, p2.name);
}
