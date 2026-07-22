// ========== Tokio para Programação Assíncrona ==========

/*
Tokio é um runtime assíncrono para Rust, projetado para facilitar a escrita de
código não bloqueante, especialmente útil para aplicações de I/O
como servidores web e clientes, bancos de dados e serviços de rede.
*/

///// ===== Exemplo blocante =====
// use std::net::TcpListener;
// use std::io::{self, Read, Write};
//
// fn main() -> io::Result<()> {
//     // Cria um ouvinte TCP que escuta a porta 8080 do localhost
//     let listener = TcpListener::bind("127.0.0.1:8080")?;
//
//     println!("Servidor rodando em 127.0.0.1:8080");
//
//     // Loop para aceitar conexões e lidar com elas
//     for stream in listener.incoming() {
//         match stream {
//             Ok(mut stream) => {
//                 println!("Nova conexão estabelecida");
//
//                 // Lê a mensagem do cliente
//                 let mut buf = [0; 1024];
//                 let bytes_read = stream.read(&mut buf)?;
//
//                 if bytes_read > 0 {
//                     let mensagem = String::from_utf8_lossy(&buf[..bytes_read]);
//                     println!("Mensagem recebida: {}", mensagem);
//
//                     let response = "Mensagem recebida com sucesso!\n";
//                     stream.write_all(response.as_bytes())?;
//                 }
//
//                 // Fecha conexão
//                 println!("Conexão encerrada");
//             },
//             Err(e) => {
//                 eprintln!("Erro ao lidar com a conexão: {}", e);
//             }
//         }
//     }
//
//     Ok(())
// }

///// ===== Exemplo assíncrono =====
use tokio::net::TcpListener;
use tokio::io::{self, AsyncReadExt, AsyncWriteExt};

#[tokio::main]
async fn main() -> io::Result<()> {
    // Cria um ouvinte TCP que escuta a porta 8080 do localhost
    let listener = TcpListener::bind("127.0.0.1:8080").await?;

    println!("Servidor rodando em 127.0.0.1:8080");

    // Loop para aceitar conexões e lidar com elas
    loop {
        let (mut socket, _) = listener.accept().await?;

        println!("Nova conexão aceita");

        tokio::spawn(async move {
            let mut buf = vec![0; 1024]; // Buffer para armazenar dados recebidos

            // Loop para ler dados do socket e escrever de volta (ecoar)
            loop {
                match socket.read(&mut buf).await {
                    Ok(n) if n == 0 => {
                        println!("Conexão encerrada pelo cliente");
                        return;
                    },
                    Ok(n) => {
                        if socket.write_all(&buf[..n]).await.is_err() {
                            println!("Erro ao escrever de volta ao cliente");
                            return;
                        }
                    },
                    Err(e) => {
                        eprintln!("Erro ao ler do socket: {}", e);
                        return;
                    }

                }
            }
        });
    }
}