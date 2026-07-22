// ========== NÃO PARALELISMO ==========

// use std::fs::File;
// use std::io::{Write, Result};
// use std::thread;
// use std::time::Duration;
//
// #[derive(Debug)]
// struct Cliente {
//     id: u32,
//     nome: String,
// }
//
// fn salvar_cliente_transformado(cliente: &Cliente) -> Result<()> {
//     let arquivo_nome = format!("cliente_{}.txt", cliente.id);
//     let mut arquivo = File::create(arquivo_nome)?;
//     writeln!(arquivo, "ID: {}\nNome: {}", cliente.id, cliente.nome.to_uppercase())
// }
//
// fn main() -> Result<()> {
//     let clientes = vec![
//         Cliente { id: 1, nome: "João".to_string() },
//         Cliente { id: 2, nome: "Maria".to_string() },
//         Cliente { id: 3, nome: "Pedro".to_string() },
//         Cliente { id: 4, nome: "Carlos".to_string() },
//         Cliente { id: 5, nome: "Ana".to_string() },
//         Cliente { id: 6, nome: "Lucas".to_string() },
//         Cliente { id: 7, nome: "Mariana".to_string() },
//         Cliente { id: 8, nome: "Paula".to_string() },
//         Cliente { id: 9, nome: "Fernando".to_string() },
//         Cliente { id: 10, nome: "Camila".to_string() },
//         Cliente { id: 11, nome: "Rafael".to_string() },
//         Cliente { id: 12, nome: "Juliana".to_string() },
//         Cliente { id: 13, nome: "Bruno".to_string() },
//         Cliente { id: 14, nome: "Amanda".to_string() },
//         Cliente { id: 15, nome: "Diego".to_string() },
//         Cliente { id: 16, nome: "Letícia".to_string() },
//         Cliente { id: 17, nome: "Rodrigo".to_string() },
//         Cliente { id: 18, nome: "Beatriz".to_string() },
//         Cliente { id: 19, nome: "Thiago".to_string() },
//         Cliente { id: 20, nome: "Carolina".to_string() },
//         Cliente { id: 21, nome: "Gustavo".to_string() },
//         Cliente { id: 22, nome: "Patrícia".to_string() },
//         Cliente { id: 23, nome: "Marcelo".to_string() },
//         Cliente { id: 24, nome: "Renata".to_string() },
//         Cliente { id: 25, nome: "Eduardo".to_string() },
//         Cliente { id: 26, nome: "Sílvia".to_string() },
//         Cliente { id: 27, nome: "Felipe".to_string() },
//         Cliente { id: 28, nome: "Vanessa".to_string() },
//         Cliente { id: 29, nome: "Ricardo".to_string() },
//         Cliente { id: 30, nome: "Laura".to_string() },
//     ];
//
//     clientes.iter()
//         .try_for_each(|cliente| {
//             thread::sleep(Duration::from_millis(500));
//             salvar_cliente_transformado(cliente)
//         })?;
//
//     Ok(())
// }

// ========== PARALELISMO ==========

use rayon::prelude::*;
// use rayon::ThreadPoolBuilder;
use std::fs::File;
use std::io::{Write, Result};
use std::thread;
use std::time::Duration;

#[derive(Debug)]
struct Cliente {
    id: u32,
    nome: String,
}

fn salvar_cliente_transformado(cliente: &Cliente) -> Result<()> {
    let arquivo_nome = format!("cliente_{}.txt", cliente.id);
    let mut arquivo = File::create(arquivo_nome)?;
    writeln!(arquivo, "ID: {}\nNome: {}", cliente.id, cliente.nome.to_uppercase())
}

fn main() -> Result<()> {
    let clientes = vec![
        Cliente { id: 1, nome: "João".to_string() },
        Cliente { id: 2, nome: "Maria".to_string() },
        Cliente { id: 3, nome: "Pedro".to_string() },
        Cliente { id: 4, nome: "Carlos".to_string() },
        Cliente { id: 5, nome: "Ana".to_string() },
        Cliente { id: 6, nome: "Lucas".to_string() },
        Cliente { id: 7, nome: "Mariana".to_string() },
        Cliente { id: 8, nome: "Paula".to_string() },
        Cliente { id: 9, nome: "Fernando".to_string() },
        Cliente { id: 10, nome: "Camila".to_string() },
        Cliente { id: 11, nome: "Rafael".to_string() },
        Cliente { id: 12, nome: "Juliana".to_string() },
        Cliente { id: 13, nome: "Bruno".to_string() },
        Cliente { id: 14, nome: "Amanda".to_string() },
        Cliente { id: 15, nome: "Diego".to_string() },
        Cliente { id: 16, nome: "Letícia".to_string() },
        Cliente { id: 17, nome: "Rodrigo".to_string() },
        Cliente { id: 18, nome: "Beatriz".to_string() },
        Cliente { id: 19, nome: "Thiago".to_string() },
        Cliente { id: 20, nome: "Carolina".to_string() },
        Cliente { id: 21, nome: "Gustavo".to_string() },
        Cliente { id: 22, nome: "Patrícia".to_string() },
        Cliente { id: 23, nome: "Marcelo".to_string() },
        Cliente { id: 24, nome: "Renata".to_string() },
        Cliente { id: 25, nome: "Eduardo".to_string() },
        Cliente { id: 26, nome: "Sílvia".to_string() },
        Cliente { id: 27, nome: "Felipe".to_string() },
        Cliente { id: 28, nome: "Vanessa".to_string() },
        Cliente { id: 29, nome: "Ricardo".to_string() },
        Cliente { id: 30, nome: "Laura".to_string() },
    ];

    // ThreadPoolBuilder::new().num_threads(4).build_global().unwrap();

    clientes.par_iter()
        .try_for_each(|cliente| {
            thread::sleep(Duration::from_millis(500));
            salvar_cliente_transformado(cliente)
        })?;

    Ok(())
}