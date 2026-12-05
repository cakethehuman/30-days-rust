// Today learning about varibales, datatypes, functions, and control
// Project : Calculator in Rust

use std::io;

fn add(a: f32, b: f32) -> f32 {
    a + b
}

fn subtract(a: f32, b: f32) -> f32 {
    a - b
}

fn times(a: f32, b: f32) -> f32 {
    a * b
}

fn devide(a: f32, b: f32) -> f32 {
    a / b
}

fn loop_add(a: f32, b: f32) -> f32 {
    let mut i: i32 = 0;
    let mut sum: f32 = 0.0;
    while i < 3 {
        sum += a + b;
        i += 1;
    }
    sum
}

fn main() {
    let a: f32 = 32.0;
    let b: f32 = 64.0;
    let hasil: f32 = add(a, b);
    let loop_add_result = loop_add(a, b);
    println!("{}", hasil);
    println!("{}", loop_add_result);

    let mut a1 = String::new();
    let mut a2 = String::new();
    let mut choice = String::new();

    println!("Enter 2 numbers : ");
    println!("Input a1 : ");
    io::stdin().read_line(&mut a1).expect("gagal");
    println!("Input a2 : ");
    io::stdin().read_line(&mut a2).expect("gagal");

    let a1n: f32 = a1.trim().parse().expect("Gagal bukan flaoat");
    let a2n: f32 = a2.trim().parse().expect("Gagal bukan float");
    println!("{} dan {}", a1n, a2n);

    println!("Choose what you want to do? 1: add, 2: sub, 3: times, 4: devide");
    io::stdin().read_line(&mut choice).expect("gagal");

    let choice_confirm: i32 = choice.trim().parse().expect("Gagal bukan int");

    if choice_confirm == 1 {
        print!("{}", add(a1n, a2n));
    } else if choice_confirm == 2 {
        print!("{}", subtract(a1n, a2n));
    } else if choice_confirm == 3 {
        print!("{}", times(a1n, a2n));
    } else if choice_confirm == 4 {
        print!("{}", devide(a1n, a2n));
    } else {
        print!("Yea put a number")
    }
}
