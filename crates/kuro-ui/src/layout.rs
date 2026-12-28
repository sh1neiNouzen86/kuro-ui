/// Responsive layout breakpoint derived from viewport width in DIPs.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Breakpoint {
    /// Narrow window (< 640 dip): compact icon nav rail, 1-column cards.
    Compact = 0,
    /// Medium window (640..960 dip): standard nav sidebar, 2-column grids.
    Medium = 1,
    /// Wide window (>= 960 dip): full nav sidebar, 3-4 column grids.
    Expanded = 2,
}

impl Breakpoint {
    pub fn from_width(width_dip: f32) -> Self {
        if width_dip < 640.0 {
            Self::Compact
        } else if width_dip < 960.0 {
            Self::Medium
        } else {
            Self::Expanded
        }
    }

    pub fn sidebar_width(self) -> f32 {
        match self {
            Self::Compact => 58.0,
            Self::Medium => 192.0,
            Self::Expanded => 228.0,
        }
    }

    pub fn grid_columns(self, max_cols: usize) -> usize {
        let cap = match self {
            Self::Compact => 1,
            Self::Medium => 2,
            Self::Expanded => max_cols.max(1),
        };
        cap.min(max_cols.max(1))
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact (<640dp)",
            Self::Medium => "Medium (640-960dp)",
            Self::Expanded => "Expanded (>=960dp)",
        }
    }
}

/// Device-independent rectangle in DIPs.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(self) -> f32 {
        self.y + self.h
    }

    pub fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.right() && py >= self.y && py <= self.bottom()
    }

    pub fn inset(self, pad: f32) -> Self {
        Self {
            x: self.x + pad,
            y: self.y + pad,
            w: (self.w - 2.0 * pad).max(0.0),
            h: (self.h - 2.0 * pad).max(0.0),
        }
    }

    pub fn inset_xy(self, px: f32, py: f32) -> Self {
        Self {
            x: self.x + px,
            y: self.y + py,
            w: (self.w - 2.0 * px).max(0.0),
            h: (self.h - 2.0 * py).max(0.0),
        }
    }

    /// Splits a left strip of `width` and returns `(left, rest)`.
    pub fn split_left(self, width: f32, gap: f32) -> (Self, Self) {
        let lw = width.min(self.w).max(0.0);
        let left = Self::new(self.x, self.y, lw, self.h);
        let rx = self.x + lw + gap;
        let rw = (self.right() - rx).max(0.0);
        (left, Self::new(rx, self.y, rw, self.h))
    }

    /// Splits a right strip of `width` and returns `(rest, right)`.
    pub fn split_right(self, width: f32, gap: f32) -> (Self, Self) {
        let rw = width.min(self.w).max(0.0);
        let right = Self::new(self.right() - rw, self.y, rw, self.h);
        let lw = (self.w - rw - gap).max(0.0);
        (Self::new(self.x, self.y, lw, self.h), right)
    }

    /// Splits a top strip of `height` and returns `(top, rest)`.
    pub fn split_top(self, height: f32, gap: f32) -> (Self, Self) {
        let th = height.min(self.h).max(0.0);
        let top = Self::new(self.x, self.y, self.w, th);
        let by = self.y + th + gap;
        let bh = (self.bottom() - by).max(0.0);
        (top, Self::new(self.x, by, self.w, bh))
    }

    /// Splits a bottom strip of `height` and returns `(rest, bottom)`.
    pub fn split_bottom(self, height: f32, gap: f32) -> (Self, Self) {
        let bh = height.min(self.h).max(0.0);
        let bottom = Self::new(self.x, self.bottom() - bh, self.w, bh);
        let th = (self.h - bh - gap).max(0.0);
        (Self::new(self.x, self.y, self.w, th), bottom)
    }

    /// Computes an adaptive equal-width grid of `count` cells, wrapping automatically by breakpoint.
    pub fn adaptive_grid(self, count: usize, max_cols: usize, row_h: f32, gap: f32, bp: Breakpoint) -> (Vec<Rect>, f32) {
        if count == 0 {
            return (Vec::new(), 0.0);
        }
        let cols = bp.grid_columns(max_cols).min(count).max(1);
        let cell_w = ((self.w - gap * (cols as f32 - 1.0)) / cols as f32).max(0.0);
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            let col = i % cols;
            let row = i / cols;
            out.push(Rect::new(
                self.x + col as f32 * (cell_w + gap),
                self.y + row as f32 * (row_h + gap),
                cell_w,
                row_h,
            ));
        }
        let rows = (count + cols - 1) / cols;
        let total_h = rows as f32 * row_h + (rows.saturating_sub(1)) as f32 * gap;
        (out, total_h)
    }

    /// Splits horizontally into `count` equal columns.
    pub fn hsplit_equal(self, count: usize, gap: f32) -> Vec<Rect> {
        if count == 0 {
            return Vec::new();
        }
        let cw = ((self.w - gap * (count as f32 - 1.0)) / count as f32).max(0.0);
        (0..count)
            .map(|i| Rect::new(self.x + i as f32 * (cw + gap), self.y, cw, self.h))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakpoint_thresholds_work() {
        assert_eq!(Breakpoint::from_width(520.0), Breakpoint::Compact);
        assert_eq!(Breakpoint::from_width(780.0), Breakpoint::Medium);
        assert_eq!(Breakpoint::from_width(1100.0), Breakpoint::Expanded);
        assert_eq!(Breakpoint::Compact.grid_columns(3), 1);
        assert_eq!(Breakpoint::Medium.grid_columns(3), 2);
        assert_eq!(Breakpoint::Expanded.grid_columns(3), 3);
    }

    #[test]
    fn adaptive_grid_wraps_cleanly() {
        let area = Rect::new(0.0, 0.0, 900.0, 400.0);
        let (cells, h) = area.adaptive_grid(3, 3, 80.0, 12.0, Breakpoint::Medium);
        assert_eq!(cells.len(), 3);
        assert!((h - 172.0).abs() < 0.01);
        assert_eq!(cells[2].y, 92.0);
    }
}
