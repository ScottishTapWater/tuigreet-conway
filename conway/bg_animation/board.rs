type Point = (i32, i32);

const BLOCK: &[Point] = &[(0, 0), (1, 0), (0, 1), (1, 1)];
const BLINKER: &[Point] = &[(0, 0), (1, 0), (2, 0)];
const GLIDER: &[Point] = &[(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)];
const TOAD: &[Point] = &[(1, 0), (2, 0), (3, 0), (0, 1), (1, 1), (2, 1)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Pattern {
    Block = 1,
    Blinker = 2,
    Glider = 3,
    Toad = 4,
}

pub struct Board {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<u8>,
    next: Vec<u8>,
    pub active: bool,
}

impl Board {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![0; width * height],
            next: vec![0; width * height],
            active: false,
        }
    }

    pub fn resize(&mut self, width: usize, height: usize) {
        let mut cells = vec![0; width * height];
        for y in 0..height.min(self.height) {
            for x in 0..width.min(self.width) {
                cells[y * width + x] = self.cells[y * self.width + x];
            }
        }
        self.width = width;
        self.height = height;
        self.cells = cells;
        self.next = vec![0; width * height];
    }

    pub fn toggle(&mut self, x: usize, y: usize) {
        if x < self.width && y < self.height {
            self.cells[y * self.width + x] ^= 1;
        }
    }

    pub fn seed(&mut self, pattern: Pattern, x: usize, y: usize) -> bool {
        let points = match pattern {
            Pattern::Block => BLOCK,
            Pattern::Blinker => BLINKER,
            Pattern::Glider => GLIDER,
            Pattern::Toad => TOAD,
        };
        if points.iter().any(|&(dx, dy)| {
            x.checked_add(dx as usize).is_none_or(|x| x >= self.width)
                || y.checked_add(dy as usize).is_none_or(|y| y >= self.height)
        }) {
            return false;
        }
        for &(dx, dy) in points {
            self.cells[(y + dy as usize) * self.width + x + dx as usize] = 1;
        }
        true
    }

    pub fn reset(&mut self) {
        self.cells.fill(0);
        self.next.fill(0);
        self.active = false;
    }

    pub fn tick(&mut self) {
        for y in 0..self.height {
            for x in 0..self.width {
                let mut neighbours = 0;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let nx = x as i32 + dx;
                        let ny = y as i32 + dy;
                        if nx >= 0 && ny >= 0 && nx < self.width as i32 && ny < self.height as i32 {
                            neighbours += self.cells[ny as usize * self.width + nx as usize];
                        }
                    }
                }
                let index = y * self.width + x;
                self.next[index] =
                    u8::from(neighbours == 3 || (self.cells[index] == 1 && neighbours == 2));
            }
        }
        std::mem::swap(&mut self.cells, &mut self.next);
    }

    pub fn activate(&mut self) -> Option<Pattern> {
        if self.active {
            return None;
        }
        let mut visited = vec![false; self.cells.len()];
        for index in 0..self.cells.len() {
            if self.cells[index] == 0 || visited[index] {
                continue;
            }
            let mut pending = vec![index];
            let mut component = Vec::new();
            visited[index] = true;
            while let Some(index) = pending.pop() {
                let point = ((index % self.width) as i32, (index / self.width) as i32);
                component.push(point);
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let (x, y) = (point.0 + dx, point.1 + dy);
                        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
                            continue;
                        }
                        let neighbour = y as usize * self.width + x as usize;
                        if self.cells[neighbour] == 1 && !visited[neighbour] {
                            visited[neighbour] = true;
                            pending.push(neighbour);
                        }
                    }
                }
            }
            if let Some(pattern) = recognise(&component) {
                self.active = true;
                if pattern == Pattern::Block {
                    self.add_glider(&component);
                }
                return Some(pattern);
            }
        }
        None
    }

    fn add_glider(&mut self, block: &[Point]) {
        let x = block.iter().map(|p| p.0).min().unwrap();
        let y = block.iter().map(|p| p.1).min().unwrap();
        for (dx, dy) in [(7, 0), (-7, 0), (0, 7), (0, -7), (4, 4), (-4, -4)] {
            let points: Vec<_> = GLIDER
                .iter()
                .map(|p| (x + dx + p.0, y + dy + p.1))
                .collect();
            if points.iter().all(|&(x, y)| {
                x >= 0
                    && y >= 0
                    && x < self.width as i32
                    && y < self.height as i32
                    && self.cells[y as usize * self.width + x as usize] == 0
            }) {
                for (x, y) in points {
                    self.cells[y as usize * self.width + x as usize] = 1;
                }
                break;
            }
        }
    }
}

fn normalise(points: &[Point]) -> Vec<Point> {
    let min_x = points.iter().map(|p| p.0).min().unwrap_or(0);
    let min_y = points.iter().map(|p| p.1).min().unwrap_or(0);
    let mut points: Vec<_> = points.iter().map(|p| (p.0 - min_x, p.1 - min_y)).collect();
    points.sort_unstable();
    points
}

fn recognise(points: &[Point]) -> Option<Pattern> {
    let points = normalise(points);
    for (pattern, seed) in [
        (Pattern::Block, BLOCK),
        (Pattern::Blinker, BLINKER),
        (Pattern::Glider, GLIDER),
        (Pattern::Toad, TOAD),
    ] {
        if points.len() != seed.len() {
            continue;
        }
        for reflection in [1, -1] {
            let mut transformed: Vec<_> = seed.iter().map(|p| (p.0 * reflection, p.1)).collect();
            for _ in 0..4 {
                if normalise(&transformed) == points {
                    return Some(pattern);
                }
                transformed = transformed.iter().map(|p| (-p.1, p.0)).collect();
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seeded(points: &[Point]) -> Board {
        let mut board = Board::new(24, 24);
        for &(x, y) in points {
            board.toggle(x as usize, y as usize);
        }
        board
    }

    fn live(board: &Board) -> Vec<Point> {
        board
            .cells
            .iter()
            .enumerate()
            .filter(|(_, c)| **c == 1)
            .map(|(i, _)| ((i % board.width) as i32, (i / board.width) as i32))
            .collect()
    }

    #[test]
    fn lone_cell_dies() {
        let mut board = seeded(&[(5, 5)]);
        board.tick();
        assert!(live(&board).is_empty());
    }

    #[test]
    fn block_is_stable() {
        let mut board = seeded(BLOCK);
        board.tick();
        assert_eq!(normalise(&live(&board)), normalise(BLOCK));
    }

    #[test]
    fn blinker_oscillates_and_returns_after_two_ticks() {
        let seed = [(4, 5), (5, 5), (6, 5)];
        let mut board = seeded(&seed);
        board.tick();
        assert_eq!(live(&board), vec![(5, 4), (5, 5), (5, 6)]);
        board.tick();
        assert_eq!(live(&board), seed);
    }

    #[test]
    fn glider_moves_diagonally_after_four_ticks() {
        let seed: Vec<_> = GLIDER.iter().map(|p| (p.0 + 4, p.1 + 4)).collect();
        let mut board = seeded(&seed);
        for _ in 0..4 {
            board.tick();
        }
        assert_eq!(normalise(&live(&board)), normalise(GLIDER));
        let expected: Vec<_> = seed.iter().map(|p| (p.0 + 1, p.1 + 1)).collect();
        let mut actual = live(&board);
        actual.sort_unstable();
        let mut expected = expected;
        expected.sort_unstable();
        assert_eq!(actual, expected);
    }

    #[test]
    fn overcrowded_centre_dies() {
        let mut board = seeded(&[(4, 4), (5, 4), (6, 4), (4, 5), (5, 5)]);
        board.tick();
        assert_eq!(board.cells[4 * board.width + 5], 0);
    }

    #[test]
    fn edges_do_not_wrap() {
        let mut board = Board::new(5, 5);
        for p in [(0, 0), (4, 0), (0, 4)] {
            board.toggle(p.0, p.1);
        }
        board.tick();
        assert!(live(&board).is_empty());
    }

    #[test]
    fn toad_returns_after_two_ticks() {
        let seed: Vec<_> = TOAD.iter().map(|p| (p.0 + 4, p.1 + 4)).collect();
        let mut board = seeded(&seed);
        board.tick();
        assert_ne!(normalise(&live(&board)), normalise(TOAD));
        board.tick();
        assert_eq!(normalise(&live(&board)), normalise(TOAD));
    }

    #[test]
    fn recognises_translated_rotated_and_reflected_patterns() {
        for (pattern, seed) in [
            (Pattern::Block, BLOCK),
            (Pattern::Blinker, BLINKER),
            (Pattern::Glider, GLIDER),
            (Pattern::Toad, TOAD),
        ] {
            for reflection in [1, -1] {
                let mut points: Vec<_> = seed.iter().map(|p| (p.0 * reflection, p.1)).collect();
                for _ in 0..4 {
                    let translated: Vec<_> = normalise(&points)
                        .iter()
                        .map(|p| (p.0 + 6, p.1 + 8))
                        .collect();
                    assert_eq!(seeded(&translated).activate(), Some(pattern));
                    points = points.iter().map(|p| (-p.1, p.0)).collect();
                }
            }
        }
    }

    #[test]
    fn unfinished_shape_does_not_activate() {
        assert_eq!(seeded(&[(1, 1), (2, 1)]).activate(), None);
    }

    #[test]
    fn larger_connected_shape_does_not_match_a_subset() {
        assert_eq!(seeded(&[(0, 0), (1, 0), (2, 0), (3, 0)]).activate(), None);
    }

    #[test]
    fn isolated_stray_cell_does_not_prevent_activation() {
        let mut board = seeded(&[(1, 1), (2, 1), (1, 2), (2, 2), (20, 20)]);
        assert_eq!(board.activate(), Some(Pattern::Block));
    }

    #[test]
    fn block_activation_keeps_block_and_adds_a_separate_glider() {
        let mut board = seeded(BLOCK);
        assert_eq!(board.activate(), Some(Pattern::Block));
        assert_eq!(live(&board).len(), 9);
        for &(x, y) in BLOCK {
            assert_eq!(board.cells[y as usize * board.width + x as usize], 1);
        }
        let glider: Vec<_> = live(&board)
            .into_iter()
            .filter(|p| !BLOCK.contains(p))
            .collect();
        assert_eq!(recognise(&glider), Some(Pattern::Glider));
        assert!(glider.iter().all(|p| p.0 >= 7));
    }

    #[test]
    fn block_near_bottom_right_still_gets_a_glider() {
        let mut board = seeded(&[(22, 22), (23, 22), (22, 23), (23, 23)]);
        assert_eq!(board.activate(), Some(Pattern::Block));
        assert_eq!(live(&board).len(), 9);
    }

    #[test]
    fn resize_preserves_overlap_and_does_not_revive_clipped_cells() {
        let mut board = seeded(&[(1, 1), (20, 20)]);
        board.resize(10, 10);
        assert_eq!(live(&board), vec![(1, 1)]);
        board.resize(24, 24);
        assert_eq!(live(&board), vec![(1, 1)]);
    }

    #[test]
    fn toggling_twice_clears_a_cell_and_outside_clicks_are_ignored() {
        let mut board = seeded(&[]);
        board.toggle(2, 3);
        board.toggle(2, 3);
        board.toggle(24, 0);
        board.toggle(0, 24);
        assert!(live(&board).is_empty());
    }

    #[test]
    fn reset_clears_cells_and_allows_a_new_trigger() {
        let mut board = seeded(BLOCK);
        board.activate();
        board.reset();
        assert!(!board.active);
        assert!(live(&board).is_empty());
        for &(x, y) in BLINKER {
            board.toggle(x as usize, y as usize);
        }
        assert_eq!(board.activate(), Some(Pattern::Blinker));
    }
}
