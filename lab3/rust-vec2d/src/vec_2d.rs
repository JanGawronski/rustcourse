pub mod vec_2d {
    use std::{ops::{Add, Sub}, fmt::{Display, Formatter}};
    pub struct Vec2D {
        x: f64,
        y: f64,
    }

    impl Vec2D {
        pub fn new(x: f64, y: f64) -> Self {
            Vec2D { x, y }
        }

        pub fn unit() -> Self {
            Vec2D { x: 1.0, y: 1.0 }
        }

        pub fn multiply(&self, scalar: f64) -> Self {
            Vec2D {
                x: self.x * scalar,
                y: self.y * scalar,
            }
        }

        pub fn dot_product(&self, other: &Vec2D) -> Self {
            Vec2D {
                x: self.x * other.x,
                y: self.y * other.y,
            }
        }

        pub fn get_x(&self) -> f64 {
            self.x
        }

        pub fn get_y(&self) -> f64 {
            self.y
        }
    }

    impl Eq for Vec2D {}

    impl PartialEq for Vec2D {
        fn eq(&self, other: &Self) -> bool {
            self.x == other.x && self.y == other.y
        }
    }

    impl Display for Vec2D {
        fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
            write!(f, "Vec2D({}, {})", self.x, self.y)
        }
    }

    impl Add for Vec2D {
        type Output = Self; // Output describes the resulting type after applying the + operator. 
                            // Self describes the current type, here it means Vec2D
    
        fn add(self, other: Vec2D) -> Self {
            Vec2D {
                x: self.x + other.x,
                y: self.y + other.y,
            }
        }
    }
    
    impl Sub for Vec2D {
        type Output = Self;
    
        fn sub(self, other: Vec2D) -> Self {
            Vec2D {
                x: self.x - other.x,
                y: self.y - other.y, 
            }
        }
    }

    impl Clone for Vec2D {
        fn clone(&self) -> Self {
            Vec2D {
                x: self.x,
                y: self.y,
            }
        }
    }

    impl Copy for Vec2D {}

}


#[cfg(test)]
mod tests {
    use super::vec_2d::Vec2D;

    #[test]
    fn test_vec2d() {
        let vec1 = Vec2D::new(1.0, 2.0);
        let vec2 = Vec2D::new(3.0, 4.0);
        let result = vec1 + vec2;
        assert_eq!(result.get_x(), 4.0);
        assert_eq!(result.get_y(), 6.0);
    }
    #[test]
    fn test_vec2d_sub() {
        let vec1 = Vec2D::new(5.0, 6.0);
        let vec2 = Vec2D::new(3.0, 4.0);
        let result = vec1 - vec2;
        assert_eq!(result.get_x(), 2.0);
        assert_eq!(result.get_y(), 2.0);
    }
    #[test]
    fn test_vec2d_multiply() {
        let vec1 = Vec2D::new(1.0, 2.0);
        let scalar = 3.0;
        let result = vec1.multiply(scalar);
        assert_eq!(result.get_x(), 3.0);
        assert_eq!(result.get_y(), 6.0);
    }
    #[test]
    fn test_vec2d_dot_product() {
        let vec1 = Vec2D::new(1.0, 2.0);
        let vec2 = Vec2D::new(3.0, 4.0);
        let result = vec1.dot_product(&vec2);
        assert_eq!(result.get_x(), 3.0);
        assert_eq!(result.get_y(), 8.0);
    }
}