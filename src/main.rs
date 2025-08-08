fn main() {
    num_limits();
    divisble_conditions();
    print_loop_sum();
    break_loop();
    println!("{}", do_square(10));
    println!("{}", is_even(6))
}

fn num_limits() {
    println!("min i8: {} max i8:{}", i8::MIN, i8::MAX);
    println!("min i16: {} max i16:{}", i16::MIN, i16::MAX);
    println!("min i32: {} max i32:{}", i32::MIN, i32::MAX);
    println!("min i64: {} max i64:{}", i64::MIN, i64::MAX);
    println!("min i128: {} max i128:{}", i128::MIN, i128::MAX);
}

fn divisble_conditions() {
    let x: i32 = 30;

    if x % 3 == 0 && x % 5 == 0 {
        println!("Yes divisible by both");
    } else if x % 3 == 0 {
        println!("Fizz")
    } else if x % 5 == 0 {
        println!("Buzz")
    } else {
        println!("Not diivisble");
    }
}

fn print_loop_sum() {
    let mut sum: i32 = 0;
    for i in 1..101 {
        if i % 2 == 0 {
            sum += i;
        }
    }

    println!("The sum is: {}", sum)
}

fn break_loop() {
    for i in 0..10000 {
        println!("{}", i);
        if i == 50 {
            break;
        }
    }
}

fn do_square(x: i32) -> i32 {
    return x * x;
}

fn is_even(i: i32) -> bool {
    if i % 2 == 0 {
        return true;
    } else {
        return false;
    }
}
