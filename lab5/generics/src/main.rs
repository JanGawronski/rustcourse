use std::ops::{
    Add,
    Div,
};

fn max<T: PartialOrd>(arr: &[T]) -> Option<&T> {
    arr.iter().reduce(|acc, e| if acc > e {acc} else {e})
}

fn mean<T>(arr: &[T]) -> Option<T>
where
    T: Copy + Add<Output = T> + Div<Output = T> + From<usize>,
{
    let sum: Option<T> = arr.iter().copied().reduce(|acc, e| acc + e);
    match sum {
        None => None,
        Some(s) => Some(s / T::from(arr.len())),
    }
}

struct Pair<T> {
    x: T,
    y: T
}

impl<T: Add<Output = T>> Add for Pair<T>
{
    type Output = Pair<T>;

    fn add(self, other: Pair<T>) -> Pair<T> {
        Pair {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}


fn main() {
    println!("Hello, world!");
}
