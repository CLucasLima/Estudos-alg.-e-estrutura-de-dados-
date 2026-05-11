use std::fs;

use crate::models::Product;

pub fn load_products_from_json(
    path: &str,
) -> Vec<Product> {

    let data =
        fs::read_to_string(path)
            .expect("Erro ao ler arquivo");

    serde_json::from_str(&data)
        .expect("Erro ao converter JSON")
}