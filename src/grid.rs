/// A two-dimensional grid of `T`.
pub struct Grid<T> {
    grid: Vec<Vec<T>>,
    rows: i32,
    columns: i32,
}

impl<T: PartialEq> Grid<T> {
    pub fn new(grid: Vec<Vec<T>>) -> Self {
        let rows = grid.len() as i32;
        let columns = grid[0].len() as i32;
        Self {
            grid,
            rows,
            columns,
        }
    }

    pub fn element_at(&self, coordinates: &Coordinates) -> Option<&T> {
        if self.is_in_bounds(coordinates) {
            let row = usize::try_from(coordinates.row).unwrap();
            let column = usize::try_from(coordinates.column).unwrap();
            Some(self.grid.get(row).unwrap().get(column).unwrap())
        } else {
            None
        }
    }

    pub fn replace_at(&mut self, coordinates: &Coordinates, element: T) {
        self.grid[coordinates.row as usize][coordinates.column as usize] = element;
    }

    pub fn all_occurrences_of(&self, element: &T) -> Vec<Coordinates> {
        self.grid
            .iter()
            .enumerate()
            .flat_map(|(row, elements)| {
                elements
                    .iter()
                    .enumerate()
                    .filter(|(_, gc)| *gc == element)
                    .map(move |(column, _)| Coordinates::new(row as i32, column as i32))
            })
            .collect()
    }

    pub fn all_occurrences_of_in_direction(
        &self,
        from: &Coordinates,
        direction: &Direction,
        element: &T,
    ) -> Vec<Coordinates> {
        let mut current = from.clone();
        let mut locations = vec![];
        loop {
            current.move_towards(direction);
            if self.is_in_bounds(&current) {
                let found_at = self
                    .element_at(&current)
                    .expect("no element present even though it was in bounds");
                if found_at == element {
                    locations.push(current.clone());
                }
            } else {
                break;
            }
        }
        locations
    }

    pub fn all_adjacent_to(&self, coordinates: &Coordinates) -> Vec<(Coordinates, &T)> {
        Direction::ALL
            .iter()
            .map(|direction| {
                let mut coordinates = coordinates.clone();
                coordinates.move_towards(direction);
                coordinates
            })
            .filter(|coordinates| self.is_in_bounds(coordinates))
            .map(|coordinates| {
                let row = coordinates.row;
                let column = coordinates.column;
                let element = &self.grid[row as usize][column as usize];
                (coordinates, element)
            })
            .collect()
    }

    fn is_in_bounds(&self, coordinates: &Coordinates) -> bool {
        (0..self.rows).contains(&coordinates.row) && (0..self.columns).contains(&coordinates.column)
    }
}

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct Coordinates {
    pub row: i32,
    pub column: i32,
}

impl Coordinates {
    pub fn new(row: i32, column: i32) -> Self {
        Self { row, column }
    }

    fn move_towards(&mut self, direction: &Direction) {
        match direction {
            Direction::NorthWest => {
                self.row -= 1;
                self.column -= 1;
            }
            Direction::North => self.row -= 1,
            Direction::NorthEast => {
                self.row -= 1;
                self.column += 1;
            }
            Direction::West => self.column -= 1,
            Direction::East => self.column += 1,
            Direction::SouthWest => {
                self.row += 1;
                self.column -= 1;
            }
            Direction::South => self.row += 1,
            Direction::SouthEast => {
                self.row += 1;
                self.column += 1;
            }
        }
    }

    pub fn move_by(&mut self, distance: &Distance) {
        self.row += distance.y;
        self.column += distance.x;
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct Distance {
    x: i32,
    y: i32,
}

impl Distance {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn between(a: &Coordinates, b: &Coordinates) -> Self {
        Self {
            x: b.column - a.column,
            y: b.row - a.row,
        }
    }

    pub fn rotated_clockwise_ninety_degrees(&self) -> Self {
        Self {
            x: -self.y,
            y: self.x,
        }
    }
}

pub enum Direction {
    NorthWest,
    North,
    NorthEast,
    West,
    East,
    SouthWest,
    South,
    SouthEast,
}

impl Direction {
    const ALL: [Direction; 8] = [
        Direction::NorthWest,
        Direction::North,
        Direction::NorthEast,
        Direction::West,
        Direction::East,
        Direction::SouthWest,
        Direction::South,
        Direction::SouthEast,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_all_occurrences_of_char_in_grid() {
        let grid = Grid::new(vec![
            vec!['+', '-', '+'],
            vec!['-', '+', '-'],
            vec!['-', '-', '+'],
        ]);
        let occurrences = grid.all_occurrences_of(&'+');
        let expected = vec![
            Coordinates::new(0, 0),
            Coordinates::new(0, 2),
            Coordinates::new(1, 1),
            Coordinates::new(2, 2),
        ];
        assert_eq!(occurrences, expected);
    }

    #[test]
    fn returns_all_coordinates_adjacent_to_middle() {
        let grid = Grid::new(vec![
            vec!['+', '-', '+'],
            vec!['-', '+', '-'],
            vec!['-', '-', '+'],
        ]);
        let middle = Coordinates::new(1, 1);
        let adjacent = grid.all_adjacent_to(&middle);
        let expected = vec![
            (Coordinates::new(0, 0), &'+'),
            (Coordinates::new(0, 1), &'-'),
            (Coordinates::new(0, 2), &'+'),
            (Coordinates::new(1, 0), &'-'),
            (Coordinates::new(1, 2), &'-'),
            (Coordinates::new(2, 0), &'-'),
            (Coordinates::new(2, 1), &'-'),
            (Coordinates::new(2, 2), &'+'),
        ];
        assert_eq!(adjacent, expected);
    }

    #[test]
    fn returns_all_coordinates_adjacent_to_upper_wall() {
        let grid = Grid::new(vec![
            vec!['+', '-', '+'],
            vec!['-', '+', '-'],
            vec!['-', '-', '+'],
        ]);
        let middle = Coordinates::new(0, 1);
        let adjacent = grid.all_adjacent_to(&middle);
        let expected = vec![
            (Coordinates::new(0, 0), &'+'),
            (Coordinates::new(0, 2), &'+'),
            (Coordinates::new(1, 0), &'-'),
            (Coordinates::new(1, 1), &'+'),
            (Coordinates::new(1, 2), &'-'),
        ];
        assert_eq!(adjacent, expected);
    }

    #[test]
    fn returns_all_adjacent_to_right_wall() {
        let grid = Grid::new(vec![
            vec!['+', '-', '+'],
            vec!['-', '+', '-'],
            vec!['-', '-', '+'],
        ]);
        let middle = Coordinates::new(1, 2);
        let adjacent = grid.all_adjacent_to(&middle);
        let expected = vec![
            (Coordinates::new(0, 1), &'-'),
            (Coordinates::new(0, 2), &'+'),
            (Coordinates::new(1, 1), &'+'),
            (Coordinates::new(2, 1), &'-'),
            (Coordinates::new(2, 2), &'+'),
        ];
        assert_eq!(adjacent, expected);
    }

    #[test]
    fn returns_all_adjacent_to_lower_left_corner() {
        let grid = Grid::new(vec![
            vec!['+', '-', '+'],
            vec!['-', '+', '-'],
            vec!['-', '-', '+'],
        ]);
        let middle = Coordinates::new(2, 0);
        let adjacent = grid.all_adjacent_to(&middle);
        let expected = vec![
            (Coordinates::new(1, 0), &'-'),
            (Coordinates::new(1, 1), &'+'),
            (Coordinates::new(2, 1), &'-'),
        ];
        assert_eq!(adjacent, expected);
    }

    #[test]
    fn returns_all_occurrences_in_direction() {
        let grid = Grid::new(vec![
            vec!['+', '-', '+'],
            vec!['-', '-', '-'],
            vec!['+', '-', '+'],
        ]);
        let upper_left = Coordinates::new(0, 0);
        let direction = Direction::SouthEast;
        let all_in_direction = grid.all_occurrences_of_in_direction(&upper_left, &direction, &'+');
        let expected = vec![Coordinates::new(2, 2)];
        assert_eq!(all_in_direction, expected);
    }

    #[test]
    fn returns_distance_between_coordinates() {
        let a = Coordinates::new(2, 10);
        let b = Coordinates::new(5, 1);
        let distance = Distance::between(&a, &b);
        let expected = Distance::new(-9, 3);
        assert_eq!(distance, expected);
    }

    #[test]
    fn rotates_distance_by_ninety_degrees_clockwise() {
        let distance = Distance::new(5, -2);
        let rotated = distance.rotated_clockwise_ninety_degrees();
        let expected = Distance::new(2, 5);
        assert_eq!(rotated, expected);
    }
}
