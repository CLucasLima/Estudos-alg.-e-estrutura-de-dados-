use crate::graph::ProductGraph;

pub fn recommend_products(
    graph: &ProductGraph,
    product_id: u32,
) -> Vec<u32> {

    graph.adjacency_list
        .get(&product_id)
        .cloned()
        .unwrap_or_default()
}