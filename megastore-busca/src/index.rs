use std::collections::HashMap;

use crate::models::Product;

pub struct ProductIndex {

    pub by_name: HashMap<String, Vec<Product>>,

    pub by_category: HashMap<String, Vec<Product>>,

    pub by_brand: HashMap<String, Vec<Product>>,
}

impl ProductIndex {

    pub fn new() -> Self {

        Self {

            by_name: HashMap::new(),

            by_category: HashMap::new(),

            by_brand: HashMap::new(),
        }
    }

    pub fn add_product(
        &mut self,
        product: Product,
    ) {

        self.by_name
            .entry(product.name.to_lowercase())
            .or_insert(Vec::new())
            .push(product.clone());

        self.by_category
            .entry(product.category.to_lowercase())
            .or_insert(Vec::new())
            .push(product.clone());

        self.by_brand
            .entry(product.brand.to_lowercase())
            .or_insert(Vec::new())
            .push(product.clone());
    }
}