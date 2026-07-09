use std::thread;
use std::time::Duration;

fn main() {
    let num_thread = thread::spawn(|| {
        for i in 1..=5 {
            println!("{}", i);
            thread::sleep(Duration::from_millis(500));
        }
    });

    let letter_thread = thread::spawn(|| {
        for c in 'a'..='e' {
            println!("{}", c);
            thread::sleep(Duration::from_millis(200));
        }
    });

    num_thread.join().unwrap();
    letter_thread.join().unwrap();
}
