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

/// What stands for the caret in a text field that only says where the field is: its left end, as
/// tall as the field. A tall one is a page of text, and its corner says nothing about the line.
pub fn field_as_caret(field: Rect, screen: Rect) -> Option<Rect> {
    let narrow = field.width() > 0 && field.height() > 0 && field.height() <= screen.height() / 8;
    let caret = Rect {
        right: field.left.saturating_add(1),
        ..field
    };
    (narrow && usable(caret, screen)).then_some(caret)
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
/// A bar that does not touch the panel stays where it is. With a known caret it goes to the side
/// of the panel that is closest to it: left or right at the height of the line, or above. Otherwise
/// it goes right above the panel, centred on it; without room there, to the top of the work area.
pub fn clear_of(at: (i32, i32), size: (i32, i32), panel: Rect, caret: Option<Rect>, work: Rect, gap: i32) -> (i32, i32) {
    let (x, y) = at;
    let (width, height) = size;
    let apart = x + width <= panel.left || x >= panel.right || y + height <= panel.top || y >= panel.bottom;
    if apart {
        return at;
    }
    if let Some(caret) = caret {
        let line = (caret.top + caret.height() / 2 - height / 2)
            .min(work.bottom - gap - height)
            .max(work.top);
        let column = (caret.left - width / 2).min(work.right - width).max(work.left);
        let closest = [
            (panel.left - gap - width, line),
            (panel.right + gap, line),
            (column, panel.top - gap - height),
        ]
        .into_iter()
        .filter(|(x, y)| *x >= work.left && x + width <= work.right && *y >= work.top)
        .min_by_key(|(x, y)| {
            let across = (x - caret.left).max(caret.left - (x + width)).max(0);
            let down = (y - caret.bottom).max(caret.top - (y + height)).max(0);
            i64::from(across).pow(2) + i64::from(down).pow(2)
        });
        if let Some(place) = closest {
            return place;
        }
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
            clear_of((1254, 670), (52, 52), panel, None, WORK, 8),
            (1254, 440),
            "centred on the panel, above it"
        );
        assert_eq!(
            clear_of((100, 100), (52, 52), panel, None, WORK, 8),
            (100, 100),
            "a bar elsewhere stays"
        );
        let whole = Rect { top: 0, ..panel };
        assert_eq!(
            clear_of((1254, 670), (52, 52), whole, None, WORK, 8),
            (1254, 0),
            "no room above: the top of the screen"
        );
    }

    #[test]
    fn with_the_caret_known_the_bar_goes_to_the_closest_side_of_the_panel() {
        // The search of the taskbar: the field is under the panel, at its left end.
        let panel = Rect {
            left: 850,
            top: 300,
            right: 1710,
            bottom: 1080,
        };
        let size = (200, 52);
        let place = |caret| clear_of((860, 980), size, panel, Some(caret), WORK, 8);
        assert_eq!(place(caret(890, 1050)), (642, 980), "left of the panel, above the taskbar");
        assert_eq!(place(caret(1690, 1050)), (1718, 980), "right of it");
        assert_eq!(place(caret(1280, 330)), (1180, 240), "a field at the top: above the panel");
        let wide = Rect {
            left: 10,
            right: 1910,
            ..panel
        };
        assert_eq!(
            clear_of((860, 980), size, wide, Some(caret(890, 1050)), WORK, 8),
            (790, 240),
            "no room at the sides"
        );
    }

    #[test]
    fn a_field_stands_for_the_caret_only_when_it_is_about_a_line_tall() {
        let field = Rect {
            left: 300,
            top: 40,
            right: 900,
            bottom: 72,
        };
        assert_eq!(
            field_as_caret(field, WORK),
            Some(Rect { right: 301, ..field }),
            "its left end, as tall as the field"
        );
        assert_eq!(field_as_caret(Rect { bottom: 700, ..field }, WORK), None, "a page of text");
        assert_eq!(field_as_caret(Rect { right: 300, ..field }, WORK), None, "empty");
    }
}
