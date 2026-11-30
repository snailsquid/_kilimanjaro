mod assets;
mod portfolio;

use std::borrow::Cow;
use std::cell::RefCell;

use gpui::{App, ApplicationHandle, WindowBounds, WindowOptions, prelude::*};

use crate::portfolio::PortfolioView;

thread_local! {
    static APPLICATION: RefCell<Option<ApplicationHandle>> = const { RefCell::new(None) };
}

fn mark_gpui_mounted() {
    if let Some(document) = web_sys::window().and_then(|w| w.document()) {
        if let Some(root) = document.document_element() {
            let existing = root.class_name();
            if !existing.split_whitespace().any(|c| c == "gpui-mounted") {
                let next = if existing.is_empty() {
                    "gpui-mounted".to_string()
                } else {
                    format!("{existing} gpui-mounted")
                };
                root.set_class_name(&next);
            }
        }
    }
}

fn main() {
    gpui_platform::web_init();
    let handle = gpui_platform::application_with_web_backend(
        gpui_platform::WebBackendPreference::Auto,
    )
    .run_embedded(|cx: &mut App| {
        if let Err(error) = cx.text_system().add_fonts(vec![
            Cow::Borrowed(include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf")),
            Cow::Borrowed(include_bytes!("../assets/fonts/IBMPlexMono-Bold.ttf")),
            Cow::Borrowed(include_bytes!("../assets/fonts/IBMPlexSerif-Regular.ttf")),
            Cow::Borrowed(include_bytes!("../assets/fonts/IBMPlexSerif-SemiBold.ttf")),
        ]) {
            web_sys::console::error_1(
                &format!("failed to load application fonts: {error:#}").into(),
            );
            return;
        }

        match cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Maximized(Default::default())),
                ..Default::default()
            },
            |_, cx| cx.new(PortfolioView::new),
        ) {
            Ok(_) => {
                mark_gpui_mounted();
                cx.activate(true);
            }
            Err(error) => {
                web_sys::console::error_1(
                    &format!("failed to open GPUI web window: {error:#}").into(),
                );
            }
        }
    });
    APPLICATION.with(|cell| *cell.borrow_mut() = Some(handle));
}
