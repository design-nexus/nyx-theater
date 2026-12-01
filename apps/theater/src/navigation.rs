//! Two-finger touchpad scrolling is how Wayland reports a browser-style swipe.
use gtk::{gdk, glib, prelude::*};
use std::{cell::RefCell, rc::Rc};
#[derive(Default)]
struct Swipe {
    x: f64,
    y: f64,
    active: bool,
    blocked: bool,
}
impl Swipe {
    fn begin(&mut self) {
        *self = Self { active: true, ..Default::default() };
    }
    fn update(&mut self, x: f64, y: f64) {
        self.x += x;
        self.y += y.abs();
    }
    fn direction(&self) -> i8 {
        if !self.active || self.blocked || self.x.abs() < 120.0 || self.x.abs() <= self.y * 2.0 {
            return 0;
        }
        if self.x < 0.0 { -1 } else { 1 }
    }
}
pub fn install(_window: &gtk::ApplicationWindow) {
    // Disabled: two-finger horizontal scroll is used by scrolling rows and hero cards.
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deliberate_horizontal_swipes_only() {
        let mut s = Swipe::default();
        s.begin();
        s.update(-140.0, 8.0);
        assert_eq!(s.direction(), -1);
        s.begin();
        s.update(-20.0, 200.0);
        assert_eq!(s.direction(), 0);
        s.begin();
        s.update(160.0, 0.0);
        assert_eq!(s.direction(), 1);
        s.begin();
        s.update(-200.0, 0.0);
        s.blocked = true;
        assert_eq!(s.direction(), 0);
    }
}
