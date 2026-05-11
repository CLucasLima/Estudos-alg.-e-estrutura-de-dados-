use std::collections::HashMap;

pub struct ProductGraph {

    pub adjacency_list:
        HashMap<u32, Vec<u32>>,
}

impl ProductGraph {

    pub fn new() -> Self {

        Self {

            adjacency_list:
                HashMap::new(),
        }
    }

    pub fn add_connection(
        &mut self,
        product_a: u32,
        product_b: u32,
    ) {

        self.adjacency_list
            .entry(product_a)
            .or_insert(Vec::new())
            .push(product_b);

        self.adjacency_list
            .entry(product_b)
            .or_insert(Vec::new())
            .push(product_a);
    }
}