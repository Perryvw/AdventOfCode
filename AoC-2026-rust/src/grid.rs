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

    pub fn iter(&self) -> GridIterator<'_, 'a> {
        GridIterator{ index: 0, grid: self }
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
