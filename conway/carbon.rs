//! RGB in a terminal emulator, a temporary eight-colour palette on the Linux
//! VT.
use std::{
  io::{self, Write},
  sync::LazyLock,
};

use tui::{buffer::Buffer, style::Color};

pub const PALETTE: [Color; 8] = [
  Color::Rgb(11, 11, 14),
  Color::Rgb(17, 17, 20),
  Color::Rgb(41, 41, 46),
  Color::Rgb(78, 22, 52),
  Color::Rgb(156, 31, 94),
  Color::Rgb(255, 43, 147),
  Color::Rgb(155, 155, 166),
  Color::Rgb(237, 237, 241),
];

static VT: LazyLock<bool> = LazyLock::new(|| {
  std::fs::read_link("/proc/self/fd/1").is_ok_and(|p| {
    p.to_string_lossy()
      .strip_prefix("/dev/tty")
      .is_some_and(|n| n.parse::<u16>().is_ok())
  })
});

pub fn palette(enable: bool) {
  if !*VT {
    return;
  }
  let mut out = io::stdout().lock();
  if enable {
    // Backgrounds have only eight colours. Mirror them for bold text.
    for i in 0..16 {
      if let Color::Rgb(r, g, b) = PALETTE[i % 8] {
        let _ = write!(out, "\x1b]P{i:x}{r:02x}{g:02x}{b:02x}");
      }
    }
  } else {
    let _ = write!(out, "\x1b]R");
  }
  let _ = out.flush();
}

pub fn map_console(buf: &mut Buffer) {
  if !*VT {
    return;
  }
  for cell in &mut buf.content {
    for colour in [&mut cell.fg, &mut cell.bg] {
      if let Some(index) = PALETTE.iter().position(|v| v == colour) {
        *colour = Color::Indexed(index as u8);
      }
    }
  }
}
