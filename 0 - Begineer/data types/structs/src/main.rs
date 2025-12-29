struct Product {
    name: String,
    price: f32,
    in_stock: boolean
}


fn main() {
  let mut book = Product {
    name: String::from("book"),
    price: 28.85,
    in_stock: true
  };
}  