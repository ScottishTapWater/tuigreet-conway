use std::time::{Duration, Instant};

use super::{
  Animation,
  Buffer,
  Rect,
  board::{Board, Pattern},
};
use crate::ui::carbon::PALETTE;

pub struct Life {
  board:      Board,
  light:      Vec<u8>,
  generation: u64,
  next:       Instant,
}

impl Life {
  pub fn new() -> Self {
    Self {
      board:      Board::new(0, 0),
      light:      Vec::new(),
      generation: 0,
      next:       Instant::now(),
    }
  }

  fn advance(&mut self) {
    self.board.tick();
    self.generation += 1;
    // Keep a quiet board moving with gliders entering from the top and left.
    if self.generation.is_multiple_of(12) {
      let b = &mut self.board;
      let (x, y) = if self.generation.is_multiple_of(24) {
        (rand::random_range(0..b.width), 0)
      } else {
        (0, rand::random_range(0..b.height))
      };
      b.seed(Pattern::Glider, x, y);
    }
    for (light, &alive) in self.light.iter_mut().zip(&self.board.cells) {
      *light = if alive == 1 {
        5
      } else {
        light.saturating_sub(1)
      };
    }
  }
}

impl Animation for Life {
  fn resize(&mut self, area: Rect) {
    // Two square cells share one tall character on the console.
    let (w, h) = (usize::from(area.width), usize::from(area.height) * 2);
    if (w, h) == (self.board.width, self.board.height) {
      return;
    }
    self.board = Board::new(w, h);
    self.light = vec![0; w * h];
    if w * h == 0 {
      return;
    }
    // Small clusters leave the space between colonies dark.
    for _ in 0..(w * h / 360).max(3) {
      let x = rand::random_range(0..w.saturating_sub(8).max(1));
      let y = rand::random_range(0..h.saturating_sub(8).max(1));
      for dy in 0..8 {
        for dx in 0..8 {
          if rand::random::<u8>() < 86 {
            self.board.toggle(x + dx, y + dy);
          }
        }
      }
    }
    self.advance();
    self.next = Instant::now() + Duration::from_millis(240);
  }

  fn step(&mut self) {
    // Input events redraw the form too. Typing must not accelerate Life.
    if !self.light.is_empty() && Instant::now() >= self.next {
      self.advance();
      self.next = Instant::now() + Duration::from_millis(240);
    }
  }

  fn render(&self, area: Rect, buf: &mut Buffer) {
    let shades = [0, 2, 3, 3, 4, 5];
    for y in 0..area.height {
      for x in 0..area.width {
        let i = usize::from(y) * 2 * self.board.width + usize::from(x);
        let upper = shades[self.light[i] as usize];
        let lower = shades[self.light[i + self.board.width] as usize];
        let cell = &mut buf[(area.x + x, area.y + y)];
        // Reserve the clock and shortcut rows on a full terminal.
        if area.height > 4 && (y == 0 || y + 1 == area.height) {
          cell.set_char(' ').set_bg(PALETTE[0]);
          continue;
        }
        if upper == 0 && lower == 0 {
          let dot = x % 4 == 0 && y % 2 == 0;
          cell
            .set_char(if dot { '·' } else { ' ' })
            .set_fg(PALETTE[2])
            .set_bg(PALETTE[0]);
        } else {
          cell
            .set_char('▀')
            .set_fg(PALETTE[upper])
            .set_bg(PALETTE[lower]);
        }
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn half_cells_and_trails() {
    let mut life = Life::new();
    let area = Rect::new(2, 3, 5, 3);
    life.resize(area);
    life.board.reset();
    life.light.fill(0);
    life.board.seed(Pattern::Blinker, 1, 1);
    life.advance();
    let mut buf = Buffer::empty(area);
    life.render(area, &mut buf);
    assert_eq!(buf[(4, 3)].fg, PALETTE[5]);
    assert_eq!(buf[(4, 3)].bg, PALETTE[5]);
    assert_eq!(buf[(4, 4)].fg, PALETTE[5]);
    assert_eq!(buf[(4, 4)].bg, PALETTE[0]);
    life.advance();
    life.render(area, &mut buf);
    assert_eq!(buf[(4, 3)].fg, PALETTE[4]);
    assert_eq!(buf[(4, 3)].bg, PALETTE[5]);
  }

  #[test]
  fn handles_resize_and_empty_frames() {
    let mut life = Life::new();
    for size in [0, 1, 5, 120, 0, 4] {
      let area = Rect::new(0, 0, size, size / 2);
      life.resize(area);
      life.step();
      life.render(area, &mut Buffer::empty(area));
    }
  }
}
