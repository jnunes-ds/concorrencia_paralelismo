// ========== Paralelismo com a lib rayon ==========
// use rayon::prelude::*;
//
// fn main() {
//     let nums = vec![1, 2, 3, 4, 5];
//
//     let squares: Vec<_> = nums.par_iter()
//         .map(|&num| num + 1)
//         .collect();
//
//     println!("Soma mais 1: {:?}", squares);
//
// }

// ========== Paralelismo Limitando número de threads ==========
use rayon::prelude::*;
use rayon::ThreadPoolBuilder;

fn main() {
    let num_threads = 4; // Não significa que cada thread vai ficar de fato num núcleo separado
    ThreadPoolBuilder::new().num_threads(num_threads).build_global().unwrap();

    let nums = vec![1, 2, 3, 4, 5];

    let mais_um: Vec<_> = nums.par_iter()
        .map(|&num| num + 1)
        .collect();

    println!("Soma mais 1: {:?}", mais_um);
}