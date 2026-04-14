use std::time::Instant;

use crate::busca::SistemaBusca;
use crate::produto::Produto;

pub fn executar_teste_desempenho() {
    let mut sistema = SistemaBusca::new();

    for i in 1..=10_000 {
        let marca = if i % 3 == 0 {
            "Nike"
        } else if i % 3 == 1 {
            "Adidas"
        } else {
            "Puma"
        };

        let categoria = if i % 2 == 0 { "Calcados" } else { "Roupas" };

        let nome = format!("Produto {} {}", marca, i);

        sistema.adicionar_produto(Produto::new(i, &nome, categoria, marca));
    }

    let inicio = Instant::now();
    let resultados = sistema.buscar_por_marca("Nike");
    let duracao = inicio.elapsed();

    println!("\n=== Teste de desempenho ===");
    println!("Base carregada com 10.000 produtos");
    println!("Busca por marca: Nike");
    println!("Quantidade encontrada: {}", resultados.len());
    println!("Tempo gasto: {:?}", duracao);
}