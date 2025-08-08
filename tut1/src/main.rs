fn main() {
    let x: i32 = 2147483647;

    println!("x: {} max is : {}", x, i8::MAX);
    println!("x: {} max is : {}", x, i16::MAX);
    println!("x: {} max is : {}", x, i32::MAX);
    println!("x: {} max is : {}", x, i64::MAX);
    println!("x: {} max is : {}", x, i128::MAX);

    if x > i32::MAX {
        print!("Yess abda hai")
    } else {
        print!("nahi hai")
    }

    for i in 0..100 {
        println!("{}", i)
    }

    let str: String = String::from("Hello world");

    println!("{}", spit_param(str));

    print!("{}", do_sum(20, 20))
}

fn spit_param(text: String) -> String {
    return text;
}

fn do_sum(a: i32, b: i32) -> i32 {
    return a + b;
}
