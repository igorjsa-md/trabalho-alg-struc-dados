use trab_busca::busca::SistemaBusca;
use trab_busca::produto::Produto;

#[test]
fn integracao_busca_e_filtro_devem_funcionar() {
    let mut sistema = SistemaBusca::new();

    sistema.adicionar_produto(Produto::new(1, "Tenis Nike Air Max", "Calcados", "Nike"));
    sistema.adicionar_produto(Produto::new(2, "Tenis Adidas Run", "Calcados", "Adidas"));
    sistema.adicionar_produto(Produto::new(3, "Camiseta Nike Dry Fit", "Roupas", "Nike"));

    let resultados = sistema.buscar_com_filtros("tenis", Some("Calcados"), None);

    assert_eq!(resultados.len(), 2);
}