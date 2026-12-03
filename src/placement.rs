use crate::config::{Corner, OverlayConfig};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub corner: Corner,
    pub margin_x: i32,
    pub margin_y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub width: i32,
    pub height: i32,
}

impl Placement {
    pub fn from_config(cfg: &OverlayConfig) -> Self {
        Self {
            corner: cfg.corner,
            margin_x: cfg.margin_x,
            margin_y: cfg.margin_y,
        }
    }

    pub fn write_to(self, cfg: &mut OverlayConfig) {
        cfg.corner = self.corner;
        cfg.margin_x = self.margin_x;
        cfg.margin_y = self.margin_y;
    }

    /// The top left point of the overlay on the screen.
    pub fn position(self, screen: Size, overlay: Size) -> (i32, i32) {
        let x = if self.corner.is_left() {
            self.margin_x
        } else {
            screen.width - overlay.width - self.margin_x
        };

        let y = if self.corner.is_top() {
            self.margin_y
        } else {
            screen.height - overlay.height - self.margin_y
        };

        (x, y)
    }

    /// Kept fully on the screen, measured from the nearest corner, so it keeps its
    /// distance to that corner on other resolutions and grows away from it.
    pub fn at(x: i32, y: i32, screen: Size, overlay: Size) -> Self {
        let x = x.clamp(0, (screen.width - overlay.width).max(0));
        let y = y.clamp(0, (screen.height - overlay.height).max(0));

        // an overlay bigger than the screen stays in the top left corner
        let left = 2 * x + overlay.width <= screen.width || overlay.width >= screen.width;
        let top = 2 * y + overlay.height <= screen.height || overlay.height >= screen.height;

        Self {
            corner: Corner::from_sides(left, top),
            margin_x: if left {
                x
            } else {
                screen.width - overlay.width - x
            },
            margin_y: if top {
                y
            } else {
                screen.height - overlay.height - y
            },
        }
    }

    pub fn moved(self, dx: i32, dy: i32, screen: Size, overlay: Size) -> Self {
        let (x, y) = self.position(screen, overlay);
        Self::at(x + dx, y + dy, screen, overlay)
    }

    /// Close to an edge, it sits exactly `gap` away from it.
    pub fn snapped(self, gap_x: i32, gap_y: i32, distance: i32) -> Self {
        let snap = |margin: i32, gap: i32| {
            if (margin - gap).abs() <= distance {
                gap
            } else {
                margin
            }
        };

        Self {
            margin_x: snap(self.margin_x, gap_x),
            margin_y: snap(self.margin_y, gap_y),
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Size = Size {
        width: 1000,
        height: 500,
    };
    const OVERLAY: Size = Size {
        width: 300,
        height: 80,
    };

    fn placement(corner: Corner, margin_x: i32, margin_y: i32) -> Placement {
        Placement {
            corner,
            margin_x,
            margin_y,
        }
    }

    #[test]
    fn position_from_each_corner() {
        let at = |corner| placement(corner, 10, 20).position(SCREEN, OVERLAY);

        assert_eq!(at(Corner::TopLeft), (10, 20));
        assert_eq!(at(Corner::TopRight), (690, 20));
        assert_eq!(at(Corner::BottomLeft), (10, 400));
        assert_eq!(at(Corner::BottomRight), (690, 400));
    }

    #[test]
    fn picks_the_nearest_corner() {
        assert_eq!(
            Placement::at(10, 20, SCREEN, OVERLAY),
            placement(Corner::TopLeft, 10, 20)
        );
        assert_eq!(
            Placement::at(690, 400, SCREEN, OVERLAY),
            placement(Corner::BottomRight, 10, 20)
        );
        assert_eq!(
            Placement::at(600, 20, SCREEN, OVERLAY),
            placement(Corner::TopRight, 100, 20)
        );
    }

    #[test]
    fn position_round_trips() {
        for corner in Corner::ALL {
            let start = placement(corner, 40, 30);
            let (x, y) = start.position(SCREEN, OVERLAY);

            assert_eq!(Placement::at(x, y, SCREEN, OVERLAY), start);
        }
    }

    #[test]
    fn stays_on_the_screen() {
        assert_eq!(
            Placement::at(-50, -50, SCREEN, OVERLAY),
            placement(Corner::TopLeft, 0, 0)
        );
        assert_eq!(
            Placement::at(5000, 5000, SCREEN, OVERLAY),
            placement(Corner::BottomRight, 0, 0)
        );
    }

    #[test]
    fn moving_across_the_middle_switches_corner() {
        let start = placement(Corner::TopLeft, 300, 20);
        let moved = start.moved(200, 0, SCREEN, OVERLAY);

        assert_eq!(moved, placement(Corner::TopRight, 200, 20));
    }

    #[test]
    fn overlay_bigger_than_the_screen() {
        let huge = Size {
            width: 2000,
            height: 1000,
        };

        assert_eq!(
            Placement::at(100, 100, SCREEN, huge),
            placement(Corner::TopLeft, 0, 0)
        );
    }

    #[test]
    fn snaps_near_the_gap_only() {
        let snap = |x, y| placement(Corner::TopRight, x, y).snapped(12, 5, 16);

        assert_eq!(snap(0, 0), placement(Corner::TopRight, 12, 5));
        assert_eq!(snap(25, 20), placement(Corner::TopRight, 12, 5));
        assert_eq!(snap(29, 22), placement(Corner::TopRight, 29, 22));
        assert_eq!(snap(300, 200), placement(Corner::TopRight, 300, 200));
    }
}
