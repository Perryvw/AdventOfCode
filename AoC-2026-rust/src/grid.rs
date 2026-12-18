pub struct Grid<'a> {
    pub width: usize,
    pub height: usize,
    cells: &'a str,
}

impl<'a> Grid<'a> {
    pub fn from_string(str: &'a str) -> Grid<'a> {
        let width = str.find('\n').unwrap_or(1);
        let height = str.len() / width;
        return Grid {
            width: width,
            height: height,
            cells: str,
        };
    }

    pub fn at(&self, x: usize, y: usize) -> Option<char> {
        if x >= self.width { return None; }
        if y >= self.height { return None; }

        return Some(self.cells.as_bytes()[y * (self.width + 1) + x] as char);
    }

    pub fn neighbours(&self, x: usize, y: usize) -> impl Iterator<Item=(usize, usize)> {
        [
            x.checked_sub(1).map(|x| (x, y)),
            x.checked_add(1).map(|x| (x, y)),
            y.checked_sub(1).map(|y| (x, y)),
            y.checked_add(1).map(|y| (x, y)),
        ]
        .into_iter()
        .flatten()
        .filter(move |&(px, py)| px < self.width && py < self.height)
    }

    pub fn iter(&self) -> GridIterator<'_, 'a> {
        GridIterator{ index: 0, grid: self }
    }

    pub fn to_string(&self) -> String {
        let mut result = String::new();
        for y in 0..self.height {
            for x in 0..self.width {
                result.push(self.at(x, y).unwrap());
            }
            result.push('\n');
        }
        return result;
    }
}

pub struct GridIterator<'grid, 'data> {
    index: usize,
    grid: &'grid Grid<'data>,
}

impl<'grid, 'data> Iterator for GridIterator<'grid, 'data> {
    type Item = (char, (usize, usize));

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

#[cfg(test)]
mod tests {
    use crate::grid::Grid;

    #[test]
    fn neighbours() {
        let inp = "123
456
789".to_string();
        let grid = Grid::from_string(&inp);

        assert_eq!(vec![(1,0),(0,1)], grid.neighbours(0, 0).collect::<Vec<(usize, usize)>>());
        assert_eq!(vec![(1,2),(2,1)], grid.neighbours(2, 2).collect::<Vec<(usize, usize)>>());
        assert_eq!(vec![(0,1),(2,1),(1,0),(1,2)], grid.neighbours(1, 1).collect::<Vec<(usize, usize)>>());
    }
}

