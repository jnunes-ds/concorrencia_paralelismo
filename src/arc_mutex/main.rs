// ========== Tentativa incorreta e ilegal ==========
// use std::thread;
// use std::time::Duration;
//
// fn main() {
//     let mut contador = 0;
//
//     let num_thread = thread::spawn(|| {
//         for _ in 0..10 {
//             contador +=1;
//             thread::sleep(Duration::from_millis(500));
//         }
//     });
//
//     num_thread.join().unwrap();
//     println!("Resultado: {}", contador);
// }

// ========== Tentativa correta e lecal com Mutex e Arc ==========
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // `Arc` permite compartilhar proprieades do mutex entre várias threads.
    // `Mutex` garante que apenas uma thread possa acessar o valor em um determinado momento.
    let contador = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        // Clona a referênca Arc para o contador para usar em uma nova thread.
        let contador_clonado = Arc::clone(&contador);
        let handle = thread::spawn(move || {
            // Bloqueia o mutex para obtec acesso ao valor.
            // A chamada `lock` pode falhar, por isso é um result e deve ser tratado.
            let mut num = contador_clonado.lock().unwrap();

            // Acesso exclusivo ao valor dentro do mutex.
            *num += 1;
        });
        handles.push(handle);
    }
    
    for handle in handles {
        handle.join().unwrap();
    }
    
    println!("Resultado: {}", *contador.lock().unwrap());
}