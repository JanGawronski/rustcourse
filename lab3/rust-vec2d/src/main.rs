mod vec_2d;

fn main() {
    let vec1 = crate::vec_2d::vec_2d::Vec2D::new(1.0, 2.0);
    let vec2 = crate::vec_2d::vec_2d::Vec2D::new(3.0, 4.0);
    let result = vec1 + vec2;
    println!("Result: ({}, {})", result.get_x(), result.get_y());
    let result_sub = vec1 - vec2;
    println!("Result Sub: ({}, {})", result_sub.get_x(), result_sub.get_y());
    let scalar = 3.0;
    let result_mul = vec1.multiply(scalar);
    println!("Result Multiply: ({}, {})", result_mul.get_x(), result_mul.get_y());
    let result_dot = vec1.dot_product(&vec2);
    println!("Result Dot Product: {}", result_dot);
}
