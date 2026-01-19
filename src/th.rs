struct Th {
    value: i32,
}

// impl Send && Sync for Th
unsafe impl Send for Th {

}
unsafe impl Sync for Th {}

fn main() {
    let th = Th { value: 42 };
    // Use th in a multi-threaded context
    println!("Th value: {}", th.value);

    let t = std::thread::spawn(move || {
        println!("Th value from thread: {}", th.value);
    });
    t.join().unwrap();
}