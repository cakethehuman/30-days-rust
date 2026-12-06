// Mutable borrow on a primitive: requires `*` (dereference) to edit the original value
fn add(a: &mut i32) {
    *a += 5;
}

// Mutable borrow on a heap type: methods like `.push_str()` auto-dereference (no `*` needed)
fn add_words(text: &mut String) {
    text.push_str("Umazing");
}

fn main() {
    // 1. Ownership & Scope: `x` lives only inside this block and is dropped at `}`
    {
        let x = 5;
        println!("[1. Scope]    x inside block = {x}");
    }

    // 2. Copy: `i32` implements Copy, so `y` stays valid after copying to `x`
    let y = 15;
    let x = y;
    println!("[2. Copy]     y = {y}, x = {x}");

    // 3. Shared Borrowing (&): `yt` is a read-only reference to `xt`
    let xt = String::from("I like words");
    let yt = &xt;
    println!("[3. Borrow]   owner = '{xt}' | ref = '{yt}'");

    // 4. Move: ownership transfers from `xt2` to `yt2` (`xt2` is now invalid)
    let xt2 = String::from("Rust day");
    let yt2 = xt2;
    println!("[4. Move]     moved to yt2 = '{yt2}'");

    // 5. Mutable Borrowing (&mut): let functions edit your variables without taking ownership
    let mut a = 5;
    println!("[5. Mut i32]  before = {a}");
    add(&mut a);
    println!("[5. Mut i32]  after  = {a}");

    let mut words = String::from("Okay man : ");
    println!("[5. Mut Str]  before = '{words}'");
    add_words(&mut words);
    println!("[5. Mut Str]  after  = '{words}'");

    // 6. Clone: explicit deep copy on the heap so both variables stay valid and independent
    let original = String::from("Rust");
    let mut cloned = original.clone();
    cloned.push_str(" is cool");
    println!("[6. Clone]    original = '{original}' | cloned = '{cloned}'");
}
