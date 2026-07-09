use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let msg = String::from("Olá, mundo!");

        thread::sleep(Duration::from_millis(1000));

        tx.send(msg).unwrap();
    });

    let received = rx.recv().unwrap();
    println!("Mensagem recebida: {}", received);
}