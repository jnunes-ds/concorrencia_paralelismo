// ========== Concorrência: Exemplo de migração de produtos ==========
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

struct Cliente {
    id: u32,
    nome: String,
}

struct Produto {
    id: u32,
    nome: String,
}

struct Pedido {
    id: u32,
    cliente_id: u32,
    produtos_id: Vec<u32>,
}

fn main() {
    let (tx_clientes, rx_clientes) = mpsc::channel();
    let (tx_produtos, rx_produtos) = mpsc::channel();

    let cliente_thread = thread::spawn(move || {
        let clientes = vec![
            Cliente { id: 1, nome: String::from("João") },
            Cliente { id: 2, nome: String::from("Maria") },
        ];

        for cliente in clientes {
            println!("Enviando cliente {} ...", cliente.nome);
            tx_clientes.send(cliente).unwrap();
            thread::sleep(Duration::from_millis(100))
        }
    });

    let produto_thread = thread::spawn(move || {
        let produtos = vec![
            Produto { id: 1, nome: String::from("Camiseta") },
            Produto { id: 2, nome: String::from("Calça") },
            Produto { id: 3, nome: String::from("Tênis") }
        ];

        for produto in produtos {
            println!("Enviando produto {} ...", produto.nome);
            tx_produtos.send(produto).unwrap();
            thread::sleep(Duration::from_millis(100));
        }
    });

    // Esperar as threads terminarem para garantir que todos os dados foram enviados
    cliente_thread.join().unwrap();
    produto_thread.join().unwrap();

    let clientes: Vec<Cliente> = rx_clientes.try_iter().collect();
    let produtos: Vec<Produto> = rx_produtos.try_iter().collect();

    if !clientes.is_empty() && !produtos.is_empty() {
        let pedido = Pedido {
            id: 1,
            cliente_id: clientes[0].id,
            produtos_id: produtos.iter().map(|p| p.id).collect()
        };
        
        println!("Pedido criado para o cliente ID: {} com os produtos IDs: {:?}", pedido.cliente_id, pedido.produtos_id);
    } else {
        println!("Não foi possível criar o pedido.")
    }
}