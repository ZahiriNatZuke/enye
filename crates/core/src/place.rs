//! Where the bar goes when it follows the text caret.

/// A rectangle in screen pixels; `right` and `bottom` are exclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub fn width(&self) -> i32 {
        self.right - self.left
    }

    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
}

/// A caret a program reports is only believed if it has a height and starts inside the screen:
/// programs without a caret answer with an empty rectangle or with one at the origin.
pub fn usable(caret: Rect, screen: Rect) -> bool {
    caret.height() > 0 && caret.width() >= 0 && caret.height() < screen.height() && screen.contains(caret.left, caret.top)
}

/// Top-left corner of a bar of `size` (width, height) for a caret, inside the work area.
///
/// The bar is centred on the caret and sits right above the line. Without room above it goes
/// right below; without room on either side it takes the side with more room and stays inside the
/// work area. It never covers the caret's line while there is room elsewhere.
pub fn at_caret(caret: Rect, size: (i32, i32), work: Rect, gap: i32) -> (i32, i32) {
    let (width, height) = size;
    let x = (caret.left - width / 2).min(work.right - width).max(work.left);
    let above = caret.top - gap - height;
    let below = caret.bottom + gap;
    let y = if above >= work.top {
        above
    } else if below + height <= work.bottom {
        below
    } else if caret.top - work.top >= work.bottom - caret.bottom {
        work.top
    } else {
        (work.bottom - height).max(work.top)
    };
    (x, y)
}

/// Top-left corner of a bar that must not sit over `panel`: the Start menu and its search panel
/// are drawn above every ordinary window, so a bar placed over them is there and cannot be seen.
/// A bar that does not touch the panel stays where it is. Otherwise it goes right above the
/// panel, centred on it; without room there, to the top of the work area.
pub fn clear_of(at: (i32, i32), size: (i32, i32), panel: Rect, work: Rect, gap: i32) -> (i32, i32) {
    let (x, y) = at;
    let (width, height) = size;
    let apart = x + width <= panel.left || x >= panel.right || y + height <= panel.top || y >= panel.bottom;
    if apart {
        return at;
    }
    let centred = (panel.left + (panel.width() - width) / 2).min(work.right - width).max(work.left);
    let above = panel.top - gap - height;
    (centred, above.max(work.top))
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORK: Rect = Rect {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1040,
    };
    const BAR: (i32, i32) = (400, 60);

    fn caret(x: i32, y: i32) -> Rect {
        Rect {
            left: x,
            top: y,
            right: x + 1,
            bottom: y + 20,
        }
    }

    #[test]
    fn the_bar_sits_centred_right_above_the_line() {
        assert_eq!(at_caret(caret(900, 500), BAR, WORK, 8), (700, 432));
    }

    #[test]
    fn without_room_above_it_goes_right_below() {
        assert_eq!(at_caret(caret(900, 30), BAR, WORK, 8), (700, 58));
    }

    #[test]
    fn it_stays_inside_the_screen_at_both_sides() {
        assert_eq!(at_caret(caret(20, 500), BAR, WORK, 8).0, 0);
        assert_eq!(at_caret(caret(1900, 500), BAR, WORK, 8).0, 1520);
    }

    #[test]
    fn a_second_monitor_to_the_left_keeps_its_own_limits() {
        let left = Rect {
            left: -1280,
            top: 0,
            right: 0,
            bottom: 984,
        };
        assert_eq!(at_caret(caret(-40, 500), BAR, left, 8), (-400, 432));
        assert_eq!(at_caret(caret(-1270, 500), BAR, left, 8).0, -1280);
    }

    #[test]
    fn a_bar_wider_than_the_screen_starts_at_its_left_edge() {
        assert_eq!(at_caret(caret(900, 500), (2400, 60), WORK, 8).0, 0);
    }

    #[test]
    fn a_work_area_too_short_takes_the_side_with_more_room() {
        let short = Rect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 100,
        };
        assert_eq!(at_caret(caret(900, 60), BAR, short, 8).1, 0, "more room above");
        assert_eq!(at_caret(caret(900, 15), BAR, short, 8).1, 40, "more room below");
    }

    #[test]
    fn empty_or_far_away_rectangles_are_not_a_caret() {
        let screen = Rect {
            left: -1280,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        assert!(usable(caret(900, 500), screen));
        assert!(usable(caret(-600, 500), screen), "on the monitor to the left");
        let empty = Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        assert!(!usable(empty, screen));
        assert!(!usable(caret(5000, 500), screen));
        let zero_width = Rect {
            left: 300,
            top: 300,
            right: 300,
            bottom: 320,
        };
        assert!(usable(zero_width, screen), "some programs report a caret without width");
        let whole = Rect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        assert!(!usable(whole, screen), "a rectangle as tall as the screen is a window, not a caret");
    }

    #[test]
    fn a_bar_over_the_start_panel_moves_right_above_it() {
        let panel = Rect {
            left: 850,
            top: 500,
            right: 1710,
            bottom: 1040,
        };
        assert_eq!(
            clear_of((1254, 670), (52, 52), panel, WORK, 8),
            (1254, 440),
            "centred on the panel, above it"
        );
        assert_eq!(clear_of((100, 100), (52, 52), panel, WORK, 8), (100, 100), "a bar elsewhere stays");
        let whole = Rect { top: 0, ..panel };
        assert_eq!(
            clear_of((1254, 670), (52, 52), whole, WORK, 8),
            (1254, 0),
            "no room above: the top of the screen"
        );
    }
}
