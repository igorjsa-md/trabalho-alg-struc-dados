use std::collections::{HashMap, HashSet};

use crate::produto::Produto;

pub struct SistemaBusca {
    pub produtos: Vec<Produto>,
    indice_geral: HashMap<String, Vec<u32>>,
    indice_nome: HashMap<String, Vec<u32>>,
    indice_categoria: HashMap<String, Vec<u32>>,
    indice_marca: HashMap<String, Vec<u32>>,
}

impl SistemaBusca {
    pub fn new() -> Self {
        Self {
            produtos: Vec::new(),
            indice_geral: HashMap::new(),
            indice_nome: HashMap::new(),
            indice_categoria: HashMap::new(),
            indice_marca: HashMap::new(),
        }
    }

    pub fn adicionar_produto(&mut self, produto: Produto) {
        let id = produto.id;

        for termo in Self::quebrar_texto(&produto.nome) {
            self.indice_nome.entry(termo.clone()).or_default().push(id);
            self.indice_geral.entry(termo).or_default().push(id);
        }

        for termo in Self::quebrar_texto(&produto.categoria) {
            self.indice_categoria.entry(termo.clone()).or_default().push(id);
            self.indice_geral.entry(termo).or_default().push(id);
        }

        for termo in Self::quebrar_texto(&produto.marca) {
            self.indice_marca.entry(termo.clone()).or_default().push(id);
            self.indice_geral.entry(termo).or_default().push(id);
        }

        self.produtos.push(produto);
    }

    pub fn buscar_geral(&self, termo: &str) -> Vec<Produto> {
        self.buscar_no_indice(&self.indice_geral, termo)
    }

    pub fn buscar_por_nome(&self, termo: &str) -> Vec<Produto> {
        self.buscar_no_indice(&self.indice_nome, termo)
    }

    pub fn buscar_por_categoria(&self, termo: &str) -> Vec<Produto> {
        self.buscar_no_indice(&self.indice_categoria, termo)
    }

    pub fn buscar_por_marca(&self, termo: &str) -> Vec<Produto> {
        self.buscar_no_indice(&self.indice_marca, termo)
    }

    pub fn buscar_com_filtros(
        &self,
        termo: &str,
        categoria: Option<&str>,
        marca: Option<&str>,
    ) -> Vec<Produto> {
        let resultados = self.buscar_geral(termo);

        resultados
            .into_iter()
            .filter(|produto| {
                let categoria_ok = match categoria {
                    Some(c) => produto.categoria.eq_ignore_ascii_case(c),
                    None => true,
                };

                let marca_ok = match marca {
                    Some(m) => produto.marca.eq_ignore_ascii_case(m),
                    None => true,
                };

                categoria_ok && marca_ok
            })
            .collect()
    }

    fn buscar_no_indice(&self, indice: &HashMap<String, Vec<u32>>, termo: &str) -> Vec<Produto> {
        let chave = termo.to_lowercase();

        let ids = indice.get(&chave).cloned().unwrap_or_default();

        let mut vistos = HashSet::new();
        let mut resultados = Vec::new();

        for id in ids {
            if vistos.insert(id) {
                if let Some(produto) = self.produtos.iter().find(|p| p.id == id) {
                    resultados.push(produto.clone());
                }
            }
        }

        resultados
    }

    fn quebrar_texto(texto: &str) -> Vec<String> {
        texto.to_lowercase()
            .split_whitespace()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::produto::Produto;

    fn sistema_exemplo() -> SistemaBusca {
        let mut sistema = SistemaBusca::new();

        sistema.adicionar_produto(Produto::new(1, "Tenis Nike Air Max", "Calcados", "Nike"));
        sistema.adicionar_produto(Produto::new(2, "Tenis Adidas Run", "Calcados", "Adidas"));
        sistema.adicionar_produto(Produto::new(3, "Camiseta Nike Dry Fit", "Roupas", "Nike"));
        sistema.adicionar_produto(Produto::new(4, "Mochila Puma Training", "Acessorios", "Puma"));

        sistema
    }

    #[test]
    fn deve_buscar_por_marca() {
        let sistema = sistema_exemplo();
        let resultados = sistema.buscar_por_marca("nike");
        assert_eq!(resultados.len(), 2);
    }

    #[test]
    fn deve_buscar_por_categoria() {
        let sistema = sistema_exemplo();
        let resultados = sistema.buscar_por_categoria("calcados");
        assert_eq!(resultados.len(), 2);
    }

    #[test]
    fn deve_buscar_por_nome() {
        let sistema = sistema_exemplo();
        let resultados = sistema.buscar_por_nome("camiseta");
        assert_eq!(resultados.len(), 1);
    }

    #[test]
    fn deve_aplicar_filtro_de_marca() {
        let sistema = sistema_exemplo();
        let resultados = sistema.buscar_com_filtros("tenis", None, Some("Nike"));
        assert_eq!(resultados.len(), 1);
        assert_eq!(resultados[0].marca, "Nike");
    }
}