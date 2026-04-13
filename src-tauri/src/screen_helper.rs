#[cfg(target_os = "macos")]
pub mod macos {
    use objc2::msg_send;
    use objc2_app_kit::NSScreen;
    use objc2_foundation::NSEdgeInsets;

    fn main_thread_marker() -> objc2::MainThreadMarker {
        // SAFETY: screen_helper functions are only called from the main thread
        // (setup hook, tray callbacks, get_screen_info command)
        unsafe { objc2::MainThreadMarker::new_unchecked() }
    }

    /// Check if main screen has a notch (same logic as Swift's NSScreen.safeAreaInsets.top > 0)
    pub fn has_notch() -> bool {
        unsafe {
            let mtm = main_thread_marker();
            if let Some(screen) = NSScreen::mainScreen(mtm) {
                // In objc2 0.6, safeAreaInsets is accessed as a method returning NSEdgeInsets
                let insets: NSEdgeInsets = msg_send![&*screen, safeAreaInsets];
                return insets.top > 0.0;
            }
        }
        false
    }

    pub fn screen_frame() -> (f64, f64, f64, f64) {
        unsafe {
            let mtm = main_thread_marker();
            if let Some(screen) = NSScreen::mainScreen(mtm) {
                let frame = screen.frame();
                return (
                    frame.origin.x,
                    frame.origin.y,
                    frame.size.width,
                    frame.size.height,
                );
            }
        }
        (0.0, 0.0, 1440.0, 900.0)
    }

    /// Collapsed notch-area frame (centered at top of screen)
    pub fn notch_frame() -> (f64, f64, f64, f64) {
        let (sx, _sy, sw, sh) = screen_frame();
        if has_notch() {
            let (w, h) = (180.0, 38.0);
            (sx + sw / 2.0 - w / 2.0, sh - h, w, h)
        } else {
            let (w, h) = (200.0, 36.0);
            (sx + sw / 2.0 - w / 2.0, sh - h - 4.0, w, h)
        }
    }

    /// Expanded frame shown when interactions are pending or on hover
    pub fn expanded_frame() -> (f64, f64, f64, f64) {
        let (x, y, w, _h) = notch_frame();
        (x - 100.0, y - 500.0, w + 200.0, 538.0)
    }

    /// Returns current mouse cursor position in Tauri logical coords (top-left origin)
    /// NSEvent.mouseLocation uses bottom-left origin; we flip it.
    pub fn mouse_location() -> (f64, f64) {
        use objc2::class;
        use objc2_foundation::NSPoint;

        let screen_h = {
            let (_, _, _, h) = screen_frame();
            h
        };

        unsafe {
            let ns_event = class!(NSEvent);
            let loc: NSPoint = objc2::msg_send![ns_event, mouseLocation];
            (loc.x, screen_h - loc.y)
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub mod macos {
    pub fn has_notch() -> bool {
        false
    }
    pub fn screen_frame() -> (f64, f64, f64, f64) {
        (0.0, 0.0, 1440.0, 900.0)
    }
    pub fn notch_frame() -> (f64, f64, f64, f64) {
        let (sx, _, sw, sh) = screen_frame();
        let (w, h) = (200.0, 36.0);
        (sx + sw / 2.0 - w / 2.0, sh - h - 4.0, w, h)
    }
    pub fn expanded_frame() -> (f64, f64, f64, f64) {
        let (x, y, w, _h) = notch_frame();
        (x - 100.0, y - 500.0, w + 200.0, 538.0)
    }
    pub fn mouse_location() -> (f64, f64) {
        (0.0, 0.0)
    }
}
