mod models;
mod index;
mod search;
mod graph;
mod recommendation;
mod data;

use index::ProductIndex;
use graph::ProductGraph;
use search::search_by_category;
use search::get_product_by_id;
use search::search_by_name;
use search::partial_search;

use recommendation::recommend_products;

use data::load_products_from_json;

fn main() {

    println!("MEGASTORE");

    // ======================
    // CARREGAR PRODUTOS
    // ======================

    let products =
        load_products_from_json(
            "data/products.json"
        );

    println!(
        "{} produtos carregados",
        products.len()
    );

    // ======================
    // INDEXAÇÃO
    // ======================

    let mut index =
        ProductIndex::new();

    for product in &products {

        index.add_product(
            product.clone()
        );
    }

    println!("Indexação concluída");

    // ======================
    // BUSCA
    // ======================

    let results =
        search_by_name(
            &index,
            "Notebook Gamer"
        );

    println!("\nRESULTADOS:");

    for product in results {

        println!("{:?}", product);
    }

    // ======================
    // GRAFO
    // ======================

    let mut graph =
        ProductGraph::new();

    graph.add_connection(1, 2);
    graph.add_connection(1, 3);
    graph.add_connection(2, 4);

    // ======================
    // RECOMENDAÇÕES
    // ======================

    let recommendations =
        recommend_products(
            &graph,
            1,
        );

    println!("\nRECOMENDACOES:");

    for id in recommendations {

        if let Some(product) =
            get_product_by_id(&products, id)
        {

            println!(
            "Produto recomendado: {}",
            product.name
            );
        }
    }
    let category_results =
    search_by_category(
        &index,
        "Eletronicos"
    );

    println!("\nBUSCA PARCIAL:");

    let partial_results =
        partial_search(
            &index,
            "gamer"
        );

    for product in partial_results {

        println!("{:?}", product);
    }
}