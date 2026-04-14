# Sistema de Busca Otimizado para Catálogo de Produtos - MegaStore

## Descrição do projeto

Este projeto foi desenvolvido como parte da disciplina de Estrutura de Dados.

A ideia foi implementar um sistema de busca eficiente para um catálogo de produtos, simulando um cenário de e-commerce com vários itens. O objetivo principal foi melhorar o tempo de resposta das buscas e organizar melhor a recuperação das informações.

O sistema permite realizar buscas por nome, categoria e marca, além de aplicar filtros e sugerir produtos relacionados.

---

## Tecnologias utilizadas

- Rust
- Cargo
- Biblioteca padrão do Rust (`std`)
- `HashMap` para indexação dos produtos
- Estrutura de grafo para recomendação
- Testes com `cargo test`

---

## Instruções de como executar o sistema de busca

1. Verifique se o Rust está instalado:

```bash
rustc --version
cargo --version
Acesse a pasta do projeto
Execute o sistema:
cargo run

Ao executar, o sistema apresenta no terminal exemplos de:

busca por marca
busca por categoria
busca por nome
busca com filtros
recomendação de produtos
teste simples de desempenho
Instruções de como executar os testes

Para rodar os testes unitários e de integração:

cargo test

Os testes verificam o funcionamento das buscas e dos filtros.

Exemplos de uso
Busca por marca

Entrada:

nike

Saída esperada:

ID: 1 | Nome: Tenis Nike Air Max | Categoria: Calcados | Marca: Nike
ID: 3 | Nome: Camiseta Nike Dry Fit | Categoria: Roupas | Marca: Nike
Busca por categoria

Entrada:

calcados

Saída esperada:

ID: 1 | Nome: Tenis Nike Air Max | Categoria: Calcados | Marca: Nike
ID: 2 | Nome: Tenis Adidas Run | Categoria: Calcados | Marca: Adidas
ID: 6 | Nome: Tenis Puma Runner | Categoria: Calcados | Marca: Puma
Busca por nome

Entrada:

camiseta

Saída esperada:

ID: 3 | Nome: Camiseta Nike Dry Fit | Categoria: Roupas | Marca: Nike
ID: 4 | Nome: Camiseta Adidas Sport | Categoria: Roupas | Marca: Adidas
Busca com filtro

Exemplo:

termo: tenis
categoria: Calcados
marca: Nike

Saída esperada:

ID: 1 | Nome: Tenis Nike Air Max | Categoria: Calcados | Marca: Nike
Recomendação de produtos

Produto base:

Tenis Nike Air Max

Sugestões:

Tenis Adidas Run
Tenis Puma Runner
Arquitetura do sistema

O projeto foi dividido em módulos para facilitar a organização:

main.rs: ponto de entrada do sistema
produto.rs: definição da estrutura de produto
busca.rs: lógica de busca, indexação e filtros
grafo.rs: recomendação de produtos
desempenho.rs: teste de desempenho
lib.rs: exposição dos módulos para testes
tests/integracao_test.rs: teste de integração
Funcionamento geral
Os produtos são carregados no sistema
Os dados são indexados usando HashMap
O usuário pode buscar por nome, marca ou categoria
O sistema permite aplicar filtros
Um grafo é usado para sugerir produtos relacionados
Um teste de desempenho mede o tempo da busca
Algoritmos e estruturas de dados utilizados

O principal recurso utilizado foi o HashMap, que permite armazenar os produtos de forma indexada.

Com isso, a busca não precisa percorrer toda a lista de produtos, tornando o acesso muito mais rápido.

Também foi utilizado um grafo simples para representar relações entre produtos, permitindo gerar recomendações.

Considerações sobre desempenho e escalabilidade

O uso de HashMap melhora significativamente o desempenho, pois permite buscas rápidas com custo próximo de O(1).