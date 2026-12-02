use std::fmt;

use itertools::Itertools;

/// Parse input into lines
pub fn parse_lines(input: &str) -> Vec<&str> {
    input.lines().collect_vec()
}

/// Parse input into groups separated by blank lines
pub fn parse_groups(input: &str) -> Vec<Vec<&str>> {
    input
        .split("\n\n")
        .map(|group| group.lines().collect_vec())
        .collect_vec()
}

/// Extract all numbers from a string
pub fn extract_numbers(s: &str) -> Vec<i64> {
    s.split(|c: char| !c.is_numeric() && c != '-')
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse().ok())
        .collect()
}

/// Parse a grid of characters
pub fn parse_grid(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect()).collect()
}

/// A generic 2D matrix structure backed by a contiguous vector.
pub struct Matrix<T> {
    data: Vec<T>,
    rows: usize,
    cols: usize,
}

impl<T: fmt::Display> fmt::Display for Matrix<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in 0..self.rows {
            for col in 0..self.cols {
                write!(f, "{}", self.get(row, col).unwrap())?;
                if col < self.cols - 1 {
                    write!(f, " ")?;
                }
            }
            if row < self.rows - 1 {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

impl<T: fmt::Debug> fmt::Debug for Matrix<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Matrix {{ rows: {}, cols: {} }}", self.rows, self.cols)?;
        for row in 0..self.rows {
            write!(f, "  [")?;
            for col in 0..self.cols {
                write!(f, "{:?}", self.get(row, col).unwrap())?;
                if col < self.cols - 1 {
                    write!(f, ", ")?;
                }
            }
            writeln!(f, "]")?;
        }
        Ok(())
    }
}

impl<T> Matrix<T> {
    /// Creates a new matrix with the given number of rows and columns,
    /// initializing all elements to the provided default value.
    ///
    /// # Arguments
    ///
    /// * `rows` - Number of rows in the matrix.
    /// * `cols` - Number of columns in the matrix.
    /// * `default` - The default value to fill the matrix with.
    pub fn new(rows: usize, cols: usize, default: T) -> Self
    where
        T: Clone,
    {
        Matrix {
            data: vec![default; rows * cols],
            rows,
            cols,
        }
    }

    /// Constructs a matrix from a vector, given the desired number of rows and columns.
    ///
    /// Returns `Some(Matrix)` if the vector length matches `rows * cols`, otherwise `None`.
    ///
    /// # Arguments
    ///
    /// * `data` - The vector containing matrix elements.
    /// * `rows` - Number of rows.
    /// * `cols` - Number of columns.
    pub fn from_vec(data: Vec<T>, rows: usize, cols: usize) -> Option<Self> {
        if data.len() == rows * cols {
            Some(Matrix { data, rows, cols })
        } else {
            None
        }
    }

    /// Returns a reference to the element at the specified row and column, or `None` if out of bounds.
    ///
    /// # Arguments
    ///
    /// * `row` - Row index.
    /// * `col` - Column index.
    pub fn get(&self, row: usize, col: usize) -> Option<&T> {
        if row < self.rows && col < self.cols {
            Some(&self.data[row * self.cols + col])
        } else {
            None
        }
    }

    /// Returns a mutable reference to the element at the specified row and column, or `None` if out of bounds.
    ///
    /// # Arguments
    ///
    /// * `row` - Row index.
    /// * `col` - Column index.
    pub fn get_mut(&mut self, row: usize, col: usize) -> Option<&mut T> {
        if row < self.rows && col < self.cols {
            Some(&mut self.data[row * self.cols + col])
        } else {
            None
        }
    }

    /// Returns an iterator over all elements in the matrix in row-major order.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.data.iter()
    }

    /// Returns an iterator over the elements of the specified row, or `None` if the row is out of bounds.
    ///
    /// # Arguments
    ///
    /// * `row` - Row index.
    pub fn iter_row(&self, row: usize) -> Option<impl Iterator<Item = &T>> {
        if row < self.rows {
            let start = row * self.cols;
            let end = start + self.cols;
            Some(self.data[start..end].iter())
        } else {
            None
        }
    }

    /// Returns the number of rows in the matrix.
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// Returns the number of columns in the matrix.
    pub fn cols(&self) -> usize {
        self.cols
    }

    /// Returns the number of elements in the matrix.
    pub fn size(&self) -> usize {
        self.cols * self.rows
    }

    /// Returns a new matrix that is the transpose of this matrix.
    /// The element at position (i, j) in the original becomes (j, i) in the result.
    pub fn transpose(&self) -> Matrix<T>
    where
        T: Clone,
    {
        let transposed_data: Vec<T> = (0..self.cols)
            .flat_map(|col| (0..self.rows).map(move |row| self.data[row * self.cols + col].clone()))
            .collect();

        Matrix {
            data: transposed_data,
            rows: self.cols,
            cols: self.rows,
        }
    }
}

#[cfg(test)]
mod matrix {
    use super::*;

    #[test]
    fn test_new_matrix() {
        let matrix = Matrix::new(3, 4, 'x');
        assert_eq!(matrix.rows(), 3);
        assert_eq!(matrix.cols(), 4);
        assert_eq!(matrix.data.len(), 12);
    }

    #[test]
    fn test_get() {
        let matrix = Matrix::new(2, 2, 'a');
        assert_eq!(matrix.get(0, 0), Some(&'a'));
        assert_eq!(matrix.get(1, 1), Some(&'a'));
    }

    #[test]
    fn test_get_out_of_bounds() {
        let matrix = Matrix::new(2, 2, 'a');
        assert_eq!(matrix.get(2, 0), None);
        assert_eq!(matrix.get(0, 2), None);
        assert_eq!(matrix.get(5, 5), None);
    }

    #[test]
    fn test_get_mut() {
        let mut matrix = Matrix::new(2, 2, 'a');
        *matrix.get_mut(0, 0).unwrap() = 'b';
        *matrix.get_mut(1, 1).unwrap() = 'c';

        assert_eq!(matrix.get(0, 0), Some(&'b'));
        assert_eq!(matrix.get(1, 1), Some(&'c'));
        assert_eq!(matrix.get(0, 1), Some(&'a'));
    }

    #[test]
    fn test_get_mut_out_of_bounds() {
        let mut matrix = Matrix::new(2, 2, 'a');
        assert_eq!(matrix.get_mut(2, 0), None);
        assert_eq!(matrix.get_mut(0, 2), None);
    }

    #[test]
    fn test_from_vec_success() {
        let data = vec![1, 2, 3, 4, 5, 6];
        let matrix = Matrix::from_vec(data, 2, 3).unwrap();

        assert_eq!(matrix.rows(), 2);
        assert_eq!(matrix.cols(), 3);
        assert_eq!(matrix.get(0, 0), Some(&1));
        assert_eq!(matrix.get(0, 2), Some(&3));
        assert_eq!(matrix.get(1, 0), Some(&4));
        assert_eq!(matrix.get(1, 2), Some(&6));
    }

    #[test]
    fn test_from_vec_wrong_size() {
        let data = vec![1, 2, 3, 4, 5];
        let matrix = Matrix::from_vec(data, 2, 3);
        assert!(matrix.is_none());
    }

    #[test]
    fn test_from_vec_empty() {
        let data: Vec<i32> = vec![];
        let matrix = Matrix::from_vec(data, 0, 0).unwrap();
        assert_eq!(matrix.rows(), 0);
        assert_eq!(matrix.cols(), 0);
    }

    #[test]
    fn test_indexing() {
        let mut matrix = Matrix::new(3, 3, 0);

        // Fill with sequential values
        for row in 0..3 {
            for col in 0..3 {
                *matrix.get_mut(row, col).unwrap() = row * 3 + col;
            }
        }

        // Verify values
        assert_eq!(matrix.get(0, 0), Some(&0));
        assert_eq!(matrix.get(0, 1), Some(&1));
        assert_eq!(matrix.get(1, 0), Some(&3));
        assert_eq!(matrix.get(2, 2), Some(&8));
    }

    #[test]
    fn test_with_different_types() {
        // Test with String
        let string_matrix = Matrix::new(2, 2, String::from("test"));
        assert_eq!(string_matrix.get(0, 0), Some(&String::from("test")));

        // Test with bool
        let bool_matrix = Matrix::new(2, 2, true);
        assert_eq!(bool_matrix.get(1, 1), Some(&true));

        // Test with Option
        let option_matrix = Matrix::new(2, 2, Some(42));
        assert_eq!(option_matrix.get(0, 0), Some(&Some(42)));
    }

    #[test]
    fn test_single_element() {
        let mut matrix = Matrix::new(1, 1, 'x');
        assert_eq!(matrix.get(0, 0), Some(&'x'));

        *matrix.get_mut(0, 0).unwrap() = 'y';
        assert_eq!(matrix.get(0, 0), Some(&'y'));
    }

    #[test]
    fn test_row_major_order() {
        let data = vec!['a', 'b', 'c', 'd', 'e', 'f'];
        let matrix = Matrix::from_vec(data, 2, 3).unwrap();

        // First row: a, b, c
        assert_eq!(matrix.get(0, 0), Some(&'a'));
        assert_eq!(matrix.get(0, 1), Some(&'b'));
        assert_eq!(matrix.get(0, 2), Some(&'c'));

        // Second row: d, e, f
        assert_eq!(matrix.get(1, 0), Some(&'d'));
        assert_eq!(matrix.get(1, 1), Some(&'e'));
        assert_eq!(matrix.get(1, 2), Some(&'f'));
    }

    #[test]
    fn test_transpose_with_string_matrix() {
        // Original 4×15 matrix
        let input = vec![
            '1', '2', '3', ' ', '3', '2', '8', ' ', ' ', '5', '1', ' ', '6', '4', ' ', ' ', '4',
            '5', ' ', '6', '4', ' ', ' ', '3', '8', '7', ' ', '2', '3', ' ', ' ', ' ', '6', ' ',
            '9', '8', ' ', ' ', '2', '1', '5', ' ', '3', '1', '4', '*', ' ', ' ', ' ', '+', ' ',
            ' ', ' ', '*', ' ', ' ', ' ', '+', ' ', ' ',
        ];

        let matrix = Matrix::from_vec(input, 4, 15).unwrap();
        let transposed = matrix.transpose();

        // Check dimensions are swapped
        assert_eq!(transposed.rows(), 15);
        assert_eq!(transposed.cols(), 4);

        // Check first row (was first column): "1 space space *"
        assert_eq!(transposed.get(0, 0), Some(&'1'));
        assert_eq!(transposed.get(0, 1), Some(&' '));
        assert_eq!(transposed.get(0, 2), Some(&' '));
        assert_eq!(transposed.get(0, 3), Some(&'*'));

        // Check second row (was second column): "24 space space"
        assert_eq!(transposed.get(1, 0), Some(&'2'));
        assert_eq!(transposed.get(1, 1), Some(&'4'));
        assert_eq!(transposed.get(1, 2), Some(&' '));
        assert_eq!(transposed.get(1, 3), Some(&' '));

        // Check a middle row (column 4 -> row 4): "369+"
        assert_eq!(transposed.get(4, 0), Some(&'3'));
        assert_eq!(transposed.get(4, 1), Some(&'6'));
        assert_eq!(transposed.get(4, 2), Some(&'9'));
        assert_eq!(transposed.get(4, 3), Some(&'+'));

        // Check last row (was last column): "space space 4 space"
        assert_eq!(transposed.get(14, 0), Some(&' '));
        assert_eq!(transposed.get(14, 1), Some(&' '));
        assert_eq!(transposed.get(14, 2), Some(&'4'));
        assert_eq!(transposed.get(14, 3), Some(&' '));
    }

    mod iterator {
        use super::*;

        #[test]
        fn test_iter() {
            let data = vec![1, 2, 3, 4];
            let matrix = Matrix::from_vec(data, 2, 2).unwrap();

            let collected: Vec<&i32> = matrix.iter().collect();
            assert_eq!(collected, vec![&1, &2, &3, &4]);
        }

        #[test]
        fn test_iter_row() {
            let data = vec!['a', 'b', 'c', 'd', 'e', 'f'];
            let matrix = Matrix::from_vec(data, 2, 3).unwrap();

            let row0: Vec<&char> = matrix.iter_row(0).unwrap().collect();
            assert_eq!(row0, vec![&'a', &'b', &'c']);

            let row1: Vec<&char> = matrix.iter_row(1).unwrap().collect();
            assert_eq!(row1, vec![&'d', &'e', &'f']);
        }

        #[test]
        fn test_iter_row_out_of_bounds() {
            let matrix = Matrix::new(2, 2, 0);
            assert!(matrix.iter_row(2).is_none());
        }
    }
}
