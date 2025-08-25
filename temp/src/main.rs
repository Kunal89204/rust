fn main() {
    let x: i32 = 10000;
    println!("{}", x);

    let a: String = String::from("Hello world");

    println!("{}", a);
    if x < 100 {
        println!("Yes it is true");
    } else {
        println!("It is false")
    }

    println!("{}", i32::MAX);

   println!("{}",  add_num(1, 3));
}

fn add_num(x: i32, y: i32) -> i32 {
    return x + y;
}
