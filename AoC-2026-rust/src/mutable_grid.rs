#[derive(Clone)]
pub struct MutableGrid<T> {
    pub width: usize,
    pub height: usize,
    cells: Vec<T>,
}

impl<T> MutableGrid<T> {
    pub fn from_string(str: &str) -> MutableGrid<char> {
        let width = str.find('\n').unwrap_or(1);
        let height = str.len() / width;
        return MutableGrid {
            width: width,
            height: height,
            cells: str.chars().collect(),
        };
    }

    pub fn at(&self, x: usize, y: usize) -> Option<&T> {
        if x >= self.width {
            return None;
        }
        if y >= self.height {
            return None;
        }

        return Some(&self.cells[y * (self.width + 1) + x]);
    }

    pub fn set(&mut self, x: usize, y: usize, value: T) {
        if x < self.width && y < self.height {
            self.cells[y * (self.width + 1) + x] = value;
        }
    }

    pub fn iter(&'_ self) -> MutableGridIterator<'_, T> {
        MutableGridIterator {
            index: 0,
            grid: self,
        }
    }
}

impl MutableGrid<char> {
    pub fn to_string(&self) -> String {
        let mut result = String::new();
        for y in 0..self.height {
            for x in 0..self.width {
                result.push(*self.at(x, y).unwrap());
            }
            result.push('\n');
        }
        return result;
    }
}

pub struct MutableGridIterator<'grid, T> {
    index: usize,
    grid: &'grid MutableGrid<T>,
}

impl<'grid, T> Iterator for MutableGridIterator<'grid, T> {
    type Item = (&'grid T, (usize, usize));

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= (self.grid.width * self.grid.height) {
            return None;
        }
        let x = self.index % self.grid.width;
        let y = self.index / self.grid.width;
        self.index += 1;
        return Some((self.grid.at(x, y).unwrap(), (x, y)));
    }
}
