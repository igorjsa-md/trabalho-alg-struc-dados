#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Produto {
    pub id: u32,
    pub nome: String,
    pub categoria: String,
    pub marca: String,
}

impl Produto {
    pub fn new(id: u32, nome: &str, categoria: &str, marca: &str) -> Self {
        Self {
            id,
            nome: nome.to_string(),
            categoria: categoria.to_string(),
            marca: marca.to_string(),
        }
    }
}