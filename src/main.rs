mod produto;
mod busca;
mod grafo;
mod desempenho;

use busca::SistemaBusca;
use desempenho::executar_teste_desempenho;
use grafo::GrafoRecomendacao;
use produto::Produto;

fn carregar_produtos() -> Vec<Produto> {
    vec![
        Produto::new(1, "Tenis Nike Air Max", "Calcados", "Nike"),
        Produto::new(2, "Tenis Adidas Run", "Calcados", "Adidas"),
        Produto::new(3, "Camiseta Nike Dry Fit", "Roupas", "Nike"),
        Produto::new(4, "Camiseta Adidas Sport", "Roupas", "Adidas"),
        Produto::new(5, "Mochila Puma Training", "Acessorios", "Puma"),
        Produto::new(6, "Tenis Puma Runner", "Calcados", "Puma"),
    ]
}

fn carregar_relacoes(grafo: &mut GrafoRecomendacao) {
    grafo.adicionar_relacao(1, 2);
    grafo.adicionar_relacao(1, 6);
    grafo.adicionar_relacao(3, 4);
    grafo.adicionar_relacao(6, 1);
}

fn imprimir_resultados(titulo: &str, resultados: &[Produto]) {
    println!("\n{}", titulo);

    if resultados.is_empty() {
        println!("Nenhum resultado encontrado.");
        return;
    }

    for produto in resultados {
        println!(
            "ID: {} | Nome: {} | Categoria: {} | Marca: {}",
            produto.id, produto.nome, produto.categoria, produto.marca
        );
    }
}

fn main() {
    let mut sistema = SistemaBusca::new();
    let mut grafo = GrafoRecomendacao::new();

    let produtos = carregar_produtos();

    for produto in produtos.clone() {
        sistema.adicionar_produto(produto);
    }

    carregar_relacoes(&mut grafo);

    let busca_marca = sistema.buscar_por_marca("nike");
    imprimir_resultados("Busca por marca: nike", &busca_marca);

    let busca_categoria = sistema.buscar_por_categoria("calcados");
    imprimir_resultados("Busca por categoria: calcados", &busca_categoria);

    let busca_nome = sistema.buscar_por_nome("camiseta");
    imprimir_resultados("Busca por nome: camiseta", &busca_nome);

    let busca_filtrada = sistema.buscar_com_filtros("tenis", Some("Calcados"), Some("Nike"));
    imprimir_resultados(
        "Busca com filtro (termo=tenis, categoria=Calcados, marca=Nike)",
        &busca_filtrada,
    );

    if let Some(produto_base) = busca_marca.first() {
        let ids_relacionados = grafo.recomendar(produto_base.id);

        println!("\nRecomendacoes para: {}", produto_base.nome);

        for id in ids_relacionados {
            if let Some(produto) = sistema.produtos.iter().find(|p| p.id == id) {
                println!(
                    "ID: {} | Nome: {} | Categoria: {} | Marca: {}",
                    produto.id, produto.nome, produto.categoria, produto.marca
                );
            }
        }
    }

    executar_teste_desempenho();
}