use std::collections::HashMap;

pub struct GrafoRecomendacao {
    pub relacoes: HashMap<u32, Vec<u32>>,
}

impl GrafoRecomendacao {
    pub fn new() -> Self {
        Self {
            relacoes: HashMap::new(),
        }
    }

    pub fn adicionar_relacao(&mut self, origem: u32, destino: u32) {
        self.relacoes.entry(origem).or_default().push(destino);
    }

    pub fn recomendar(&self, produto_id: u32) -> Vec<u32> {
        self.relacoes.get(&produto_id).cloned().unwrap_or_default()
    }
}