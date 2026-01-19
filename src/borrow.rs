fn main() {
    let mut s = String::from("hello");

    let r1 = &mut s;
    println!("{}", r1);

    s.insert(0, 'X');
    
    let r2 = &mut s;
    println!("{}", r2);
}
