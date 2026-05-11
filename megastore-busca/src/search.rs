use crate::index::ProductIndex;
use crate::models::Product;

pub fn search_by_name(
    index: &ProductIndex,
    query: &str,
) -> Vec<Product> {

    index.by_name
        .get(&query.to_lowercase())
        .cloned()
        .unwrap_or_default()
}

pub fn search_by_category(
    index: &ProductIndex,
    category: &str,
) -> Vec<Product> {

    index.by_category
        .get(&category.to_lowercase())
        .cloned()
        .unwrap_or_default()
}

pub fn get_product_by_id(
    products: &Vec<Product>,
    id: u32,
) -> Option<Product> {

    for product in products {

        if product.id == id {
            return Some(product.clone());
        }
    }

    None
}

pub fn partial_search(
    index: &ProductIndex,
    query: &str,
) -> Vec<Product> {

    let mut results = Vec::new();

    for (name, products) in &index.by_name {

        if name.contains(
            &query.to_lowercase()
        ) {

            for product in products {

                results.push(
                    product.clone()
                );
            }
        }
    }

    results
}