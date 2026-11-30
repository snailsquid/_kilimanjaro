use std::sync::Arc;

use gpui::prelude::*;
use gpui::{
    AnyElement, Background, Context, CursorStyle, Div, FocusHandle, FontWeight, HighlightStyle,
    ImageSource, KeyDownEvent, ObjectFit, ScrollEvent, ScrollHandle, StyledText, Window, div,
    img, linear_color_stop, linear_gradient, point, px, relative, rgb, rgba,
};

use crate::assets::PortfolioAssets;

const KLEIN_BLUE: u32 = 0x1e1ef2;
const KLEIN_SURFACE: u32 = 0x1818de;
const KLEIN_HOVER: u32 = 0x2626ff;
const CHALK_WHITE: u32 = 0xf6f6ff;
const CHALK_MUTED: u32 = 0xf6f6ffcc;
const CHALK_SUBTLE: u32 = 0xf6f6ff99;
const HAIRLINE: u32 = 0xf6f6ff8c;
const HAIRLINE_STRONG: u32 = 0xf6f6ffe0;
const CORAL_TOP: u32 = 0xff4e2a;
const CORAL_BOT: u32 = 0xffa675;

const FONT_MONO: &str = "IBM Plex Mono";
const FONT_SERIF: &str = "IBM Plex Serif";

struct ProjectCard {
    index: &'static str,
    category: &'static str,
    title: &'static str,
    summary: &'static str,
    tags: &'static [&'static str],
}

const PROJECTS: [ProjectCard; 4] = [
    ProjectCard {
        index: "01",
        category: "INTERACTIVE WEB",
        title: "Kinetic Archive",
        summary: "Spatial editorial microsite with real-time WebGPU surface studies and tactile typography.",
        tags: &["WEBGPU", "EDITORIAL", "SHADER"],
    },
    ProjectCard {
        index: "02",
        category: "BRANDED GAME",
        title: "Signal Runner",
        summary: "Browser-native arcade campaign experience engineered for 60fps mobile and desktop play.",
        tags: &["PLAYABLE", "ARCADE", "60FPS"],
    },
    ProjectCard {
        index: "03",
        category: "PLAYABLE EXPERIENCE",
        title: "Soundfield 07",
        summary: "Generative audiovisual toy pairing procedural synthesis with responsive 1-bit visuals.",
        tags: &["WEB AUDIO", "1-BIT", "INTERACTIVE"],
    },
    ProjectCard {
        index: "04",
        category: "CREATIVE PROTOTYPE",
        title: "Optical Grid",
        summary: "Experimental design-tool sandbox exploring risograph dithering and GPU layout primitives.",
        tags: &["RUST", "WASM", "RISOGRAPH"],
    },
];

const ROLES: [(&str, &str); 4] = [
    ("01", "game-programmer"),
    ("02", "creative-developer"),
    ("03", "frontend-programmer"),
    ("04", "software-engineer"),
];

const SERVICES: [&str; 3] = [
    "Interactive websites",
    "Branded games",
    "Creative prototypes",
];

fn coral_gradient() -> Background {
    linear_gradient(
        180.0,
        linear_color_stop(rgb(CORAL_TOP), 0.0),
        linear_color_stop(rgb(CORAL_BOT), 1.0),
    )
}

fn now_ms() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map(|p| p.now())
        .unwrap_or(0.0)
}

fn publish_scroll_state(current: f32, target: f32, animating: bool) {
    if let Some(root) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
    {
        let _ = root.set_attribute("data-scroll-y", &format!("{current:.1}"));
        let _ = root.set_attribute("data-scroll-target-y", &format!("{target:.1}"));
        let _ = root.set_attribute("data-scroll-animating", if animating { "1" } else { "0" });
    }
}

fn open_mailto() {
    if let Some(window) = web_sys::window() {
        let _ = window.location().set_href("mailto:work@arkk.dev");
    }
}

fn open_external(url: &str) {
    if let Some(window) = web_sys::window() {
        let _ = window.open_with_url_and_target(url, "_blank");
    }
}

pub struct PortfolioView {
    assets: PortfolioAssets,
    focus_handle: FocusHandle,
    scroll_handle: ScrollHandle,
    current_scroll_y: f32,
    target_scroll_y: f32,
    ease_speed: f32,
    animating: bool,
    last_frame_ms: Option<f64>,
    focused_once: bool,
}

impl PortfolioView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        publish_scroll_state(0.0, 0.0, false);
        Self {
            assets: PortfolioAssets::load(),
            focus_handle: cx.focus_handle(),
            scroll_handle: ScrollHandle::new(),
            current_scroll_y: 0.0,
            target_scroll_y: 0.0,
            ease_speed: 12.0,
            animating: false,
            last_frame_ms: None,
            focused_once: false,
        }
    }

    fn max_scroll_y(&self) -> f32 {
        let max_y: f32 = self.scroll_handle.max_offset().y.into();
        max_y.max(0.0)
    }

    fn sync_current_from_handle(&mut self) {
        if !self.animating {
            let offset_y: f32 = self.scroll_handle.offset().y.into();
            let actual = (-offset_y).clamp(0.0, self.max_scroll_y());
            self.current_scroll_y = actual;
            self.target_scroll_y = actual;
        }
    }

    fn animate_scroll_to(
        &mut self,
        target_y: f32,
        speed: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.sync_current_from_handle();
        let max_y = self.max_scroll_y();
        self.target_scroll_y = target_y.clamp(0.0, max_y);
        self.ease_speed = speed;
        self.start_scroll_animation(window, cx);
    }

    fn animate_scroll_by(
        &mut self,
        delta_y: f32,
        speed: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.sync_current_from_handle();
        let max_y = self.max_scroll_y();
        self.target_scroll_y = (self.target_scroll_y + delta_y).clamp(0.0, max_y);
        self.ease_speed = speed;
        self.start_scroll_animation(window, cx);
    }

    fn start_scroll_animation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if (self.target_scroll_y - self.current_scroll_y).abs() < 0.5 {
            self.current_scroll_y = self.target_scroll_y;
            self.scroll_handle
                .set_offset(point(px(0.0), px(-self.current_scroll_y)));
            self.animating = false;
            self.last_frame_ms = None;
            publish_scroll_state(self.current_scroll_y, self.target_scroll_y, false);
            cx.notify();
            return;
        }

        if self.animating {
            publish_scroll_state(self.current_scroll_y, self.target_scroll_y, true);
            return;
        }

        self.animating = true;
        self.last_frame_ms = Some(now_ms());
        publish_scroll_state(self.current_scroll_y, self.target_scroll_y, true);
        self.schedule_scroll_frame(window, cx);
    }

    fn schedule_scroll_frame(&self, window: &mut Window, cx: &mut Context<Self>) {
        let entity = cx.entity().downgrade();
        window.on_next_frame(move |window, cx| {
            let _ = entity.update(cx, |this, cx| {
                this.step_scroll(window, cx);
            });
        });
    }

    fn step_scroll(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.animating {
            return;
        }

        let now = now_ms();
        let dt_secs = self
            .last_frame_ms
            .map(|prev| ((now - prev) / 1000.0).clamp(0.004, 0.05) as f32)
            .unwrap_or(1.0 / 60.0);
        self.last_frame_ms = Some(now);

        let max_y = self.max_scroll_y();
        self.target_scroll_y = self.target_scroll_y.clamp(0.0, max_y);

        let diff = self.target_scroll_y - self.current_scroll_y;
        let alpha = 1.0 - (-self.ease_speed * dt_secs).exp();
        self.current_scroll_y += diff * alpha;

        if (self.target_scroll_y - self.current_scroll_y).abs() < 0.5 {
            self.current_scroll_y = self.target_scroll_y;
            self.animating = false;
            self.last_frame_ms = None;
        }

        self.scroll_handle
            .set_offset(point(px(0.0), px(-self.current_scroll_y)));
        publish_scroll_state(self.current_scroll_y, self.target_scroll_y, self.animating);
        cx.notify();

        if self.animating {
            self.schedule_scroll_frame(window, cx);
        }
    }

    fn on_scroll_wheel(
        &mut self,
        event: &ScrollEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Intercept wheel deltas so stepped mouse wheels glide smoothly while trackpads stay crisp.
        let delta_y: f32 = event.delta.pixel_delta(px(36.0)).y.into();
        if delta_y.abs() < 0.01 {
            return;
        }
        cx.stop_propagation();
        let speed = if event.delta.precise() { 16.0 } else { 11.5 };
        self.animate_scroll_by(-delta_y, speed, window, cx);
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let vh: f32 = window.viewport_size().height.into();
        let page_step = (vh * 0.85).max(280.0);
        match event.keystroke.key.as_str() {
            "down" => self.animate_scroll_by(140.0, 12.0, window, cx),
            "up" => self.animate_scroll_by(-140.0, 12.0, window, cx),
            "pagedown" | "space" => self.animate_scroll_by(page_step, 9.5, window, cx),
            "pageup" => self.animate_scroll_by(-page_step, 9.5, window, cx),
            "home" => self.animate_scroll_to(0.0, 8.5, window, cx),
            "end" => {
                let max_y = self.max_scroll_y();
                self.animate_scroll_to(max_y, 8.5, window, cx);
            }
            _ => return,
        }
        cx.stop_propagation();
    }

    fn crop_mark_row(&self) -> Div {
        div()
            .w_full()
            .h(px(1.0))
            .bg(rgba(HAIRLINE))
            .relative()
            .child(
                div()
                    .absolute()
                    .left(px(-10.0))
                    .top(px(-10.0))
                    .w(px(1.0))
                    .h(px(21.0))
                    .bg(rgba(HAIRLINE_STRONG)),
            )
            .child(
                div()
                    .absolute()
                    .right(px(-10.0))
                    .top(px(-10.0))
                    .w(px(1.0))
                    .h(px(21.0))
                    .bg(rgba(HAIRLINE_STRONG)),
            )
    }

    fn render_header(&self, is_mobile: bool, cx: &mut Context<Self>) -> Div {
        let nav_link = |id: &'static str, label: &'static str, target_y: f32, cx: &mut Context<Self>| {
            div()
                .id(id)
                .cursor(CursorStyle::PointingHand)
                .px_2()
                .py_1()
                .text_size(px(13.0))
                .text_color(rgba(CHALK_MUTED))
                .hover(|s| s.text_color(rgb(CHALK_WHITE)).underline())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.animate_scroll_to(target_y, 8.0, window, cx);
                }))
                .child(label)
        };

        let about_y = if is_mobile { 1040.0 } else { 680.0 };
        let work_y = if is_mobile { 1620.0 } else { 1090.0 };
        let avail_y = if is_mobile { 3380.0 } else { 2150.0 };

        div()
            .w_full()
            .border_b_1()
            .border_color(rgba(HAIRLINE))
            .px(px(if is_mobile { 16.0 } else { 32.0 }))
            .py(px(16.0))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap_4()
            .child(
                div()
                    .id("nav-brand")
                    .cursor(CursorStyle::PointingHand)
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(15.0))
                    .text_color(rgb(CHALK_WHITE))
                    .hover(|s| s.opacity(0.85))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.animate_scroll_to(0.0, 8.0, window, cx);
                    }))
                    .child("arkk.dev"),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(if is_mobile { 8.0 } else { 20.0 }))
                    .when(!is_mobile, |this| {
                        this.child(nav_link("nav-about", "/home/ark", about_y, cx))
                            .child(nav_link("nav-work", "selected-work", work_y, cx))
                            .child(nav_link("nav-avail", "available", avail_y, cx))
                    })
                    .child(
                        div()
                            .id("nav-cta")
                            .cursor(CursorStyle::PointingHand)
                            .px(px(12.0))
                            .py(px(6.0))
                            .border_1()
                            .border_color(rgba(HAIRLINE_STRONG))
                            .text_color(rgb(CHALK_WHITE))
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(13.0))
                            .hover(|s| s.bg(rgb(CHALK_WHITE)).text_color(rgb(KLEIN_BLUE)))
                            .on_click(|_, _, _| open_mailto())
                            .child("work@arkk.dev ↗"),
                    ),
            )
    }

    fn render_hero(
        &self,
        viewport_w: f32,
        is_mobile: bool,
        is_compact: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let pad_x = if is_mobile { 20.0 } else { 40.0 };
        let pad_y = if is_mobile { 32.0 } else { 56.0 };
        let portrait_w = if is_mobile {
            (viewport_w - pad_x * 2.0 - 24.0).clamp(220.0, 300.0)
        } else if is_compact {
            280.0
        } else {
            330.0
        };
        let portrait_h = portrait_w * (978.0 / 560.0);

        let container_w = viewport_w.min(1180.0);
        let available_left_w = if is_mobile {
            (container_w - pad_x * 2.0).max(240.0)
        } else {
            (container_w - pad_x * 2.0 - portrait_w - 64.0).max(280.0)
        };

        let imperf_w = (available_left_w * 0.98).min(640.0);
        let title_scale = imperf_w / 1023.0;
        let perfect_w = 596.0 * title_scale;
        let perfect_h = 198.0 * title_scale;
        let imperf_h = 238.0 * title_scale;

        let work_y = if is_mobile { 1620.0 } else { 1090.0 };

        let creative_dev_line = StyledText::new(
            "> Creative developer for interactive web, branded games & playable experiences",
        )
        .with_highlights([(
            2..20,
            HighlightStyle {
                font_weight: Some(FontWeight::BOLD),
                ..Default::default()
            },
        )]);

        let left_col = div()
            .flex_1()
            .min_w(px(0.0))
            .flex()
            .flex_col()
            .justify_between()
            .gap(px(26.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(rgba(CHALK_SUBTLE))
                            .child("ARKK.DEV // PORTFOLIO PROTOTYPE"),
                    )
                    // Progressive-defocus editorial serif headline ("Perfect Imperfection")
                    .child(
                        div()
                            .mt(px(6.0))
                            .flex()
                            .flex_col()
                            .child(
                                img(ImageSource::Image(Arc::clone(&self.assets.title_perfect)))
                                    .w(px(perfect_w))
                                    .h(px(perfect_h))
                                    .object_fit(ObjectFit::Contain),
                            )
                            .child(
                                div()
                                    .relative()
                                    .mt(px(-14.0 * title_scale))
                                    .pb(px(18.0 * title_scale))
                                    // Editorial coral-orange gradient block flush with "I", sitting under/behind the baseline of "Im" (Post3.png)
                                    .child(
                                        div()
                                            .absolute()
                                            .left(px(34.0 * title_scale))
                                            .top(px(imperf_h * 0.62))
                                            .w(px(244.0 * title_scale))
                                            .h(px(imperf_h * 0.42))
                                            .bg(coral_gradient()),
                                    )
                                    .child(
                                        img(ImageSource::Image(Arc::clone(
                                            &self.assets.title_imperfection,
                                        )))
                                        .w(px(imperf_w))
                                        .h(px(imperf_h))
                                        .object_fit(ObjectFit::Contain),
                                    ),
                            ),
                    ),
            )
            // Positioning copy from Post3.png
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .max_w(px(560.0))
                    .child(
                        div()
                            .w_full()
                            .text_size(px(if is_mobile { 14.0 } else { 15.0 }))
                            .line_height(relative(1.55))
                            .text_color(rgb(CHALK_WHITE))
                            .child("> A touch of artistic taste in building technology"),
                    )
                    .child(
                        div()
                            .w_full()
                            .text_size(px(if is_mobile { 14.0 } else { 15.0 }))
                            .line_height(relative(1.55))
                            .text_color(rgb(CHALK_WHITE))
                            .child(creative_dev_line),
                    )
                    .child(
                        div()
                            .w_full()
                            .text_size(px(if is_mobile { 13.0 } else { 14.5 }))
                            .line_height(relative(1.55))
                            .text_color(rgba(CHALK_MUTED))
                            .child("> Bandung, Indonesia. Working with teams worldwide."),
                    ),
            )
            // Primary CTAs — crisp chalk-white & 1px architectural hairline contrast (no orange spam)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(12.0))
                    .pt(px(6.0))
                    .child(
                        div()
                            .id("hero-email-cta")
                            .cursor(CursorStyle::PointingHand)
                            .px(px(18.0))
                            .py(px(11.0))
                            .bg(rgb(CHALK_WHITE))
                            .text_color(rgb(KLEIN_BLUE))
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(13.5))
                            .hover(|s| s.opacity(0.9))
                            .on_click(|_, _, _| open_mailto())
                            .child("Let's build together ↗"),
                    )
                    .child(
                        div()
                            .id("hero-work-cta")
                            .cursor(CursorStyle::PointingHand)
                            .px(px(16.0))
                            .py(px(10.0))
                            .border_1()
                            .border_color(rgba(HAIRLINE_STRONG))
                            .text_color(rgb(CHALK_WHITE))
                            .text_size(px(13.5))
                            .hover(|s| s.bg(rgb(KLEIN_HOVER)))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.animate_scroll_to(work_y, 8.0, window, cx);
                            }))
                            .child("Selected Work ↓"),
                    ),
            );

        // Right column: Hairline-framed 1-bit dithered portrait with extending crop marks (Post1.png motif)
        let right_col = div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(
                div()
                    .relative()
                    .border_1()
                    .border_color(rgb(CHALK_WHITE))
                    .p(px(6.0))
                    .bg(rgb(KLEIN_BLUE))
                    // Extending hairline crop marks at corners
                    .child(
                        div()
                            .absolute()
                            .top(px(-18.0))
                            .left(px(-1.0))
                            .w(px(1.0))
                            .h(px(18.0))
                            .bg(rgba(HAIRLINE_STRONG)),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(px(-1.0))
                            .left(px(-18.0))
                            .w(px(18.0))
                            .h(px(1.0))
                            .bg(rgba(HAIRLINE_STRONG)),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(px(-18.0))
                            .right(px(-1.0))
                            .w(px(1.0))
                            .h(px(18.0))
                            .bg(rgba(HAIRLINE_STRONG)),
                    )
                    .child(
                        div()
                            .absolute()
                            .bottom(px(-18.0))
                            .left(px(-1.0))
                            .w(px(1.0))
                            .h(px(18.0))
                            .bg(rgba(HAIRLINE_STRONG)),
                    )
                    .child(
                        div()
                            .absolute()
                            .bottom(px(-1.0))
                            .right(px(-18.0))
                            .w(px(18.0))
                            .h(px(1.0))
                            .bg(rgba(HAIRLINE_STRONG)),
                    )
                    .child(
                        img(ImageSource::Image(Arc::clone(&self.assets.portrait)))
                            .w(px(portrait_w))
                            .h(px(portrait_h))
                            .object_fit(ObjectFit::Cover),
                    ),
            )
            .child(
                div()
                    .w(px(portrait_w + 12.0))
                    .mt(px(10.0))
                    .flex()
                    .flex_row()
                    .justify_between()
                    .text_size(px(11.0))
                    .text_color(rgba(CHALK_SUBTLE))
                    .child("FIG. 01 — /home/ark")
                    .child("1-BIT DITHER"),
            );

        div()
            .relative()
            .w_full()
            .px(px(pad_x))
            .py(px(pad_y))
            .overflow_hidden()
            // Faint out-of-focus background geometric arrow (Post3.png motif)
            .child(
                img(ImageSource::Image(Arc::clone(&self.assets.bg_arrow)))
                    .absolute()
                    .right(px(-40.0))
                    .bottom(px(-60.0))
                    .w(px(420.0))
                    .h(px(370.0))
                    .object_fit(ObjectFit::Contain)
                    .opacity(0.45),
            )
            .child(
                div()
                    .relative()
                    .w_full()
                    .flex()
                    .when(is_mobile, |d| d.flex_col().gap(px(44.0)))
                    .when(!is_mobile, |d| {
                        d.flex_row().items_center().justify_between().gap(px(48.0))
                    })
                    .child(left_col)
                    .child(right_col),
            )
    }

    fn render_about(&self, is_mobile: bool) -> Div {
        let pad_x = if is_mobile { 20.0 } else { 40.0 };
        let pad_y = if is_mobile { 40.0 } else { 64.0 };

        let desc_col = div()
            .flex_1()
            .flex()
            .flex_col()
            .gap(px(22.0))
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(if is_mobile { 26.0 } else { 32.0 }))
                    .text_color(rgb(CHALK_WHITE))
                    .child("/home/ark"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(15.0))
                            .text_color(rgb(CHALK_WHITE))
                            .child("$ cat ~/.config/desc.txt"),
                    )
                    .child(
                        div()
                            .text_size(px(if is_mobile { 15.0 } else { 17.0 }))
                            .line_height(relative(1.6))
                            .text_color(rgba(CHALK_MUTED))
                            .max_w(px(480.0))
                            .child("User Experience-first game developer and creative programmer"),
                    ),
            )
            .child(
                div()
                    .pt(px(12.0))
                    .border_t_1()
                    .border_color(rgba(HAIRLINE))
                    .text_size(px(14.0))
                    .text_color(rgba(CHALK_MUTED))
                    .child("> Bandung, Indonesia. Working with teams worldwide."),
            );

        let roles_col = div()
            .flex_1()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(15.0))
                    .text_color(rgb(CHALK_WHITE))
                    .child("$ ls /bin/roles"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .border_t_1()
                    .border_color(rgba(HAIRLINE))
                    .children(ROLES.iter().map(|(idx, role)| {
                        div()
                            .border_b_1()
                            .border_color(rgba(HAIRLINE))
                            .py(px(14.0))
                            .px(px(8.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap_4()
                            .hover(|s| s.bg(rgb(KLEIN_HOVER)))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_3()
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(rgba(CHALK_SUBTLE))
                                            .child(*idx),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(if is_mobile { 14.0 } else { 15.0 }))
                                            .text_color(rgb(CHALK_WHITE))
                                            .child(*role),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(rgba(CHALK_SUBTLE))
                                    .child("[EXEC]"),
                            )
                    })),
            );

        div()
            .w_full()
            .px(px(pad_x))
            .py(px(pad_y))
            .flex()
            .when(is_mobile, |d| d.flex_col().gap(px(36.0)))
            .when(!is_mobile, |d| d.flex_row().gap(px(56.0)))
            .child(desc_col)
            .child(roles_col)
    }

    fn render_work(&self, is_mobile: bool) -> Div {
        let pad_x = if is_mobile { 20.0 } else { 40.0 };
        let pad_y = if is_mobile { 40.0 } else { 64.0 };

        let build_card = |idx: usize, project: &ProjectCard| -> AnyElement {
            let thumb = self.assets.project_thumb(idx);
            div()
                .flex_1()
                .min_w(px(0.0))
                .border_1()
                .border_color(rgba(HAIRLINE))
                .bg(rgb(KLEIN_SURFACE))
                .flex()
                .flex_col()
                .hover(|s| s.border_color(rgb(CHALK_WHITE)).bg(rgb(KLEIN_HOVER)))
                .child(
                    div()
                        .w_full()
                        .h(px(if is_mobile { 200.0 } else { 240.0 }))
                        .border_b_1()
                        .border_color(rgba(HAIRLINE))
                        .overflow_hidden()
                        .child(img(thumb).size_full().object_fit(ObjectFit::Cover)),
                )
                .child(
                    div()
                        .p(px(20.0))
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_size(px(11.0))
                                        .text_color(rgba(CHALK_SUBTLE))
                                        .child(format!("{} // {}", project.index, project.category)),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .text_color(rgba(CHALK_SUBTLE))
                                        .child("↗"),
                                ),
                        )
                        .child(
                            div()
                                .font_family(FONT_SERIF)
                                .text_size(px(26.0))
                                .text_color(rgb(CHALK_WHITE))
                                .child(project.title),
                        )
                        .child(
                            div()
                                .text_size(px(13.0))
                                .line_height(relative(1.55))
                                .text_color(rgba(CHALK_MUTED))
                                .child(project.summary),
                        )
                        .child(
                            div()
                                .pt(px(6.0))
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .gap(px(8.0))
                                .children(project.tags.iter().map(|tag| {
                                    div()
                                        .px(px(8.0))
                                        .py(px(3.0))
                                        .border_1()
                                        .border_color(rgba(HAIRLINE))
                                        .text_size(px(10.0))
                                        .text_color(rgba(CHALK_MUTED))
                                        .child(*tag)
                                })),
                        ),
                )
                .into_any_element()
        };

        let grid: AnyElement = if is_mobile {
            div()
                .flex()
                .flex_col()
                .gap(px(24.0))
                .children(
                    PROJECTS
                        .iter()
                        .enumerate()
                        .map(|(i, p)| build_card(i, p)),
                )
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(28.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(28.0))
                        .child(build_card(0, &PROJECTS[0]))
                        .child(build_card(1, &PROJECTS[1])),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(28.0))
                        .child(build_card(2, &PROJECTS[2]))
                        .child(build_card(3, &PROJECTS[3])),
                )
                .into_any_element()
        };

        div()
            .w_full()
            .px(px(pad_x))
            .py(px(pad_y))
            .flex()
            .flex_col()
            .gap(px(28.0))
            .child(
                div()
                    .flex()
                    .when(is_mobile, |d| d.flex_col().gap_2())
                    .when(!is_mobile, |d| {
                        d.flex_row().items_end().justify_between()
                    })
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .font_weight(FontWeight::BOLD)
                                    .text_size(px(13.0))
                                    .text_color(rgba(CHALK_SUBTLE))
                                    .child("$ ls -la ~/selected-work"),
                            )
                            .child(
                                div()
                                    .font_family(FONT_SERIF)
                                    .text_size(px(if is_mobile { 36.0 } else { 48.0 }))
                                    .text_color(rgb(CHALK_WHITE))
                                    .child("Selected Work"),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(rgba(CHALK_SUBTLE))
                            .child("PROTOTYPE SHOWCASE // 04 PLACEHOLDER STUDIES"),
                    ),
            )
            .child(grid)
    }

    fn render_available(&self, is_mobile: bool) -> Div {
        let pad_x = if is_mobile { 20.0 } else { 40.0 };
        let pad_y = if is_mobile { 44.0 } else { 72.0 };
        let avail_scale = if is_mobile { 0.44 } else { 0.78 };

        let services_col = div()
            .flex_1()
            .flex()
            .flex_col()
            .gap(px(24.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .children(SERVICES.iter().map(|service| {
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(if is_mobile { 17.0 } else { 20.0 }))
                            .text_color(rgb(CHALK_WHITE))
                            .child(*service)
                    })),
            )
            .child(
                div()
                    .text_size(px(15.0))
                    .text_color(rgba(CHALK_MUTED))
                    .child("English & Bahasa Indonesia"),
            )
            .child(
                div()
                    .text_size(px(15.0))
                    .line_height(relative(1.6))
                    .text_color(rgba(CHALK_MUTED))
                    .child("Remote, GMT+7, flexible hours for EU/US teams"),
            );

        // Contact lockup matching Post2.png: coral-orange square sits behind & touching the end ("er")
        // of "Let's build together" right beside "work@arkk.dev".
        let contact_col = div()
            .flex_1()
            .flex()
            .flex_col()
            .justify_between()
            .gap(px(28.0))
            .child(
                div()
                    .id("avail-email-cta")
                    .cursor(CursorStyle::PointingHand)
                    .relative()
                    .pb(px(14.0))
                    .hover(|s| s.opacity(0.9))
                    .on_click(|_, _, _| open_mailto())
                    // Coral-orange square anchored tightly behind the "er" of "Let's build together"
                    .child(
                        div()
                            .absolute()
                            .left(px(188.0))
                            .top(px(10.0))
                            .w(px(50.0))
                            .h(px(50.0))
                            .bg(coral_gradient()),
                    )
                    .child(
                        div()
                            .relative()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .font_weight(FontWeight::BOLD)
                                    .text_size(px(18.0))
                                    .line_height(relative(1.3))
                                    .text_color(rgb(CHALK_WHITE))
                                    .child("Let's build together"),
                            )
                            .child(
                                div()
                                    .text_size(px(18.0))
                                    .line_height(relative(1.3))
                                    .text_color(rgb(CHALK_WHITE))
                                    .underline()
                                    .child("work@arkk.dev"),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(px(12.0))
                    .child(
                        div()
                            .id("link-bio")
                            .cursor(CursorStyle::PointingHand)
                            .px(px(14.0))
                            .py(px(8.0))
                            .border_1()
                            .border_color(rgba(HAIRLINE_STRONG))
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(13.0))
                            .text_color(rgb(CHALK_WHITE))
                            .hover(|s| s.bg(rgb(CHALK_WHITE)).text_color(rgb(KLEIN_BLUE)))
                            .on_click(|_, _, _| open_external("https://www.arkk.dev/"))
                            .child("Link in bio ↗"),
                    )
                    .child(
                        div()
                            .id("link-github")
                            .cursor(CursorStyle::PointingHand)
                            .px(px(14.0))
                            .py(px(8.0))
                            .border_1()
                            .border_color(rgba(HAIRLINE))
                            .text_size(px(13.0))
                            .text_color(rgba(CHALK_MUTED))
                            .hover(|s| s.border_color(rgb(CHALK_WHITE)).text_color(rgb(CHALK_WHITE)))
                            .on_click(|_, _, _| open_external("https://github.com/snailsquid"))
                            .child("GitHub ↗"),
                    ),
            );

        div()
            .relative()
            .w_full()
            .px(px(pad_x))
            .py(px(pad_y))
            .overflow_hidden()
            .child(
                img(ImageSource::Image(Arc::clone(&self.assets.bg_arrow)))
                    .absolute()
                    .right(px(-20.0))
                    .bottom(px(-40.0))
                    .w(px(360.0))
                    .h(px(320.0))
                    .object_fit(ObjectFit::Contain)
                    .opacity(0.35),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .gap(px(36.0))
                    .child(
                        img(ImageSource::Image(Arc::clone(&self.assets.title_available)))
                            .w(px(736.0 * avail_scale))
                            .h(px(203.0 * avail_scale))
                            .object_fit(ObjectFit::Contain),
                    )
                    .child(
                        div()
                            .flex()
                            .when(is_mobile, |d| d.flex_col().gap(px(36.0)))
                            .when(!is_mobile, |d| d.flex_row().gap(px(56.0)))
                            .child(services_col)
                            .child(contact_col),
                    ),
            )
    }

    fn render_footer(&self, is_mobile: bool) -> Div {
        let pad_x = if is_mobile { 20.0 } else { 40.0 };
        let brand_scale = if is_mobile { 0.45 } else { 0.85 };

        div()
            .w_full()
            .px(px(pad_x))
            .pt(px(28.0))
            .pb(px(36.0))
            .flex()
            .flex_col()
            .gap(px(20.0))
            .child(
                img(ImageSource::Image(Arc::clone(&self.assets.title_arkk_dev)))
                    .w(px(645.0 * brand_scale))
                    .h(px(190.0 * brand_scale))
                    .object_fit(ObjectFit::Contain),
            )
            .child(
                div()
                    .w_full()
                    .pt(px(16.0))
                    .border_t_1()
                    .border_color(rgba(HAIRLINE))
                    .flex()
                    .when(is_mobile, |d| d.flex_col().gap_2())
                    .when(!is_mobile, |d| {
                        d.flex_row().items_center().justify_between()
                    })
                    .text_size(px(12.0))
                    .text_color(rgba(CHALK_SUBTLE))
                    .child("arkk.dev — Perfect Imperfection // Built with Rust + GPUI Web")
                    .child(
                        div()
                            .id("footer-email")
                            .cursor(CursorStyle::PointingHand)
                            .text_color(rgb(CHALK_WHITE))
                            .hover(|s| s.underline())
                            .on_click(|_, _, _| open_mailto())
                            .child("work@arkk.dev"),
                    ),
            )
    }
}

impl Render for PortfolioView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.focused_once {
            self.focused_once = true;
            window.focus(&self.focus_handle, cx);
        }

        let viewport_w: f32 = window.viewport_size().width.into();
        let is_mobile = viewport_w < 760.0;
        let is_compact = viewport_w < 1040.0;

        div()
            .id("portfolio-scroll")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::on_key_down))
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll_handle)
            .bg(rgb(KLEIN_BLUE))
            .font_family(FONT_MONO)
            .text_color(rgb(CHALK_WHITE))
            .child(
                div()
                    .relative()
                    .w_full()
                    .on_scroll(cx.listener(Self::on_scroll_wheel))
                    .flex()
                    .flex_col()
                    .items_center()
                    // Subtle risograph grain overlay across the canvas
                    .child(
                        img(ImageSource::Image(Arc::clone(&self.assets.grain_overlay)))
                            .absolute()
                            .inset_0()
                            .size_full()
                            .object_fit(ObjectFit::Cover)
                            .opacity(0.65),
                    )
                    // Centered architectural hairline-framed column
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .max_w(px(1180.0))
                            .border_l_1()
                            .border_r_1()
                            .border_color(rgba(HAIRLINE))
                            .flex()
                            .flex_col()
                            .child(self.render_header(is_mobile, cx))
                            .child(self.render_hero(viewport_w, is_mobile, is_compact, cx))
                            .child(self.crop_mark_row())
                            .child(self.render_about(is_mobile))
                            .child(self.crop_mark_row())
                            .child(self.render_work(is_mobile))
                            .child(self.crop_mark_row())
                            .child(self.render_available(is_mobile))
                            .child(self.crop_mark_row())
                            .child(self.render_footer(is_mobile)),
                    ),
            )
    }
}
