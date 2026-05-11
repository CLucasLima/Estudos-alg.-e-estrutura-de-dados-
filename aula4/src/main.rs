use std::rc::Rc;

struct Node {
    value: i32,
    next: Option<Rc<Node>>,
}

impl Node {
    fn new(value: i32) -> Rc<Node> {
        Rc::new(Node {
            value,
            next: None,
        })
    }


    fn append(node: &Rc<Node>, value: i32) -> Rc<Node> {
        Rc::new(Node {
            value,
            next: Some(Rc::clone(node)),
        })
    }
} 

fn main() {
    //cria o primeiro nó
    let first = Node::new(10);
    //Adiciona mais um nó a lista.
    let second = Node::append(&first, 20);

    println!("Primeiro nó: {}", first.value);
    println!("Segundo nó: {}", second.value);
}