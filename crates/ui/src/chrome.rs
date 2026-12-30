//! The window's chrome: top bar, rail, page header, notice, and the keyboard.
//!
//! The shell owns *where* everything goes and *how* it looks; the application owns what a
//! screen means. The page is a callback that returns the application's own actions, so
//! the shell never matches on them and a new screen never touches this file.
//!
//! What the chrome guarantees, because four applications each got one of these wrong:
//!
//! - the theme is applied on the frame the preference changes, and the native title bar
//!   is told on the first active frames (`vn_ui::theme::refresh_window_theme`);
//! - a screen change resets the scroll to the top, for the few frames the new page needs
//!   to settle;
//! - `Ctrl/Cmd+1..9` selects the first nine screens in [`Screen::ALL`], the same order
//!   the rail shows;
//! - a notice is drawn once, in one place, and dismissed by one event.
//!
//! This is a local copy of `vn-shell` 0.3.5's chrome, with one change: the application
//! owns its top bar. It draws the same red tile as the window icon, drops the suite's
//! tagline, puts the version beside the name and gives the application a slot at the
//! right for the Profile and Scan buttons. The rest of the chrome is unchanged; a
//! future `vn-shell` release that makes that slot configurable can replace this file.

use egui::{Align, Align2, Layout, RichText, Sense, Ui, Vec2};
use vn_core::notice::{Notice, Tone};
use vn_ui::labels::Labels;
use vn_ui::{icons, theme, widgets};

use vn_shell::meta::AppMeta;
use vn_shell::prefs::WindowPrefs;
use vn_ui::screen::Screen;

/// What the chrome itself wants done, as opposed to what a page wants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShellEvent<S> {
    /// The person chose a screen.
    SetScreen(S),
    /// The person switched the palette.
    SetDark(bool),
    /// The person dismissed the notice.
    DismissNotice,
}

/// One frame, split into what the shell asked for and what the page asked for.
#[derive(Debug)]
pub struct FrameOutput<S, A> {
    /// The chrome's own events.
    pub events: Vec<ShellEvent<S>>,
    /// The actions the page returned, forwarded unchanged.
    pub actions: Vec<A>,
}

/// What the chrome needs to know about the current frame that is not its own state.
pub struct View<'a, S: Screen> {
    /// A badge count for a screen, or `None` for no badge.
    pub badges: Option<&'a dyn Fn(S) -> Option<usize>>,
    /// Something drawn at the right of the top bar — a status dot, a connection state.
    pub status: Option<&'a dyn Fn(&mut Ui)>,
    /// Something drawn at the right of the top bar, immediately left of the theme
    /// switch. In a right-to-left layout the first widget added is nearest the switch.
    pub top_tools: Option<&'a dyn Fn(&mut Ui)>,
    /// Something drawn at the right of the page header — a search field, a button.
    pub header_tools: Option<&'a dyn Fn(&mut Ui)>,
    /// Whether work is in progress, which shows a spinner in the top bar.
    pub busy: bool,
    /// The notice to show, if there is one.
    ///
    /// Owned rather than borrowed so a page callback can hold `&mut` on the application's
    /// own notice field in the same frame.
    pub notice: Option<Notice>,
}

impl<S: Screen> Default for View<'_, S> {
    fn default() -> Self {
        Self {
            badges: None,
            status: None,
            top_tools: None,
            header_tools: None,
            busy: false,
            notice: None,
        }
    }
}

/// The chrome's own state: what is on screen, not what is true about the machine.
pub struct Chrome {
    meta: AppMeta,
    screen: dyn_screen::ScreenValue,
    dark: bool,
    applied_dark: Option<bool>,
    last_screen: Option<String>,
    reset_scroll: u8,
    labels: Labels,
    /// The application tile, loaded once from the same RGBA the window icon uses.
    tile: Option<egui::TextureHandle>,
}

/// A small type-erasure helper so `Chrome` can hold any `Screen` value.
///
/// The alternative — a second generic parameter on `Chrome` — would force every caller to
/// name the type twice, and there is exactly one screen enum per application.
mod dyn_screen {
    use vn_ui::screen::Screen;

    /// A boxed screen, compared by its slug.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(crate) struct ScreenValue {
        slug: &'static str,
    }

    impl ScreenValue {
        pub(crate) fn of<S: Screen>(screen: S) -> Self {
            Self { slug: screen.slug() }
        }

        pub(crate) fn as_str(&self) -> &'static str {
            self.slug
        }
    }
}

impl Chrome {
    /// Build the chrome, opening on the screen the preferences name (or `initial`).
    ///
    /// The chrome's words are English; an application whose window speaks another
    /// language calls [`Chrome::with_labels`] instead.
    #[must_use]
    pub fn new<S: Screen>(meta: AppMeta, initial: S, prefs: &WindowPrefs) -> Self {
        Self::with_labels(meta, initial, prefs, Labels::ENGLISH)
    }

    /// Build the chrome with the application's own words.
    #[must_use]
    pub fn with_labels<S: Screen>(meta: AppMeta, initial: S, prefs: &WindowPrefs, labels: Labels) -> Self {
        let screen = S::from_slug(&prefs.screen).unwrap_or(initial);
        Self {
            meta,
            screen: dyn_screen::ScreenValue::of(screen),
            dark: prefs.dark,
            applied_dark: None,
            last_screen: None,
            reset_scroll: 4,
            labels,
            tile: None,
        }
    }

    /// The screen currently showing.
    #[must_use]
    pub fn screen_slug(&self) -> &'static str {
        self.screen.as_str()
    }

    /// Whether the dark palette is in force.
    #[must_use]
    pub fn is_dark(&self) -> bool {
        self.dark
    }

    /// Draw one frame.
    ///
    /// `page` receives each screen as the *caller's* type: it is called with the screen
    /// that is showing, which the shell resolved from `Screen::ALL`.
    pub fn show<A, S: Screen>(
        &mut self,
        root: &mut Ui,
        view: &View<'_, S>,
        page: &mut dyn FnMut(&mut Ui, S) -> Vec<A>,
    ) -> FrameOutput<S, A> {
        let context = root.ctx().clone();
        if self.applied_dark != Some(self.dark) {
            theme::apply(&context, self.dark);
            self.applied_dark = Some(self.dark);
        }
        theme::refresh_window_theme(&context);

        let mut events = Vec::new();
        let page_changed = self.last_screen.as_deref() != Some(self.screen.as_str());
        if page_changed {
            self.last_screen = Some(self.screen.as_str().to_owned());
            self.reset_scroll = 4;
        }

        self.top_bar(root, view, &mut events);
        self.rail(root, view, &mut events);

        let actions = self.content(root, view, page);
        self.notice(&context, view, &mut events);
        if let Some(screen) = self.keyboard(&context, S::ALL) {
            self.screen = dyn_screen::ScreenValue::of(screen);
            events.push(ShellEvent::SetScreen(screen));
        }

        FrameOutput { events, actions }
    }

    fn top_bar<S: Screen>(&mut self, root: &mut Ui, view: &View<'_, S>, events: &mut Vec<ShellEvent<S>>) {
        let palette = theme::palette(root.ctx());
        let geometry = self.meta.brand.geometry;
        if self.tile.is_none() {
            let image = egui::ColorImage::from_rgba_unmultiplied([64, 64], crate::brand::TILE);
            let texture = root
                .ctx()
                .load_texture("accounting-tile", image, egui::TextureOptions::LINEAR);
            self.tile = Some(texture);
        }
        let tile = self.tile.as_ref().map(|texture| texture.id());
        let title = format!("{} {}", self.meta.brand.name, self.meta.version);
        egui::Panel::top("vn-top")
            .exact_size(geometry.top_bar)
            .frame(
                egui::Frame::new()
                    .fill(palette.surface)
                    .inner_margin(egui::Margin::symmetric(18, 8)),
            )
            .show(root, |ui| {
                ui.horizontal_centered(|ui| {
                    if let Some(tile) = tile {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                        ui.painter().image(
                            tile,
                            rect,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            egui::Color32::WHITE,
                        );
                    }
                    ui.add_space(9.0);
                    ui.label(
                        RichText::new(title)
                            .size(15.0)
                            .family(vn_ui::fonts::semibold())
                            .color(palette.text),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let theme_label = if self.dark {
                            self.labels.theme_light
                        } else {
                            self.labels.theme_dark
                        };
                        if widgets::chip(ui, false, theme_label).clicked() {
                            self.dark = !self.dark;
                            events.push(ShellEvent::SetDark(self.dark));
                        }
                        if let Some(tools) = view.top_tools {
                            ui.add_space(8.0);
                            tools(ui);
                        }
                        if view.busy {
                            ui.add_space(8.0);
                            ui.spinner();
                        }
                        if let Some(status) = view.status {
                            ui.add_space(10.0);
                            status(ui);
                        }
                    });
                });
            });
    }

    fn rail<S: Screen>(&mut self, root: &mut Ui, view: &View<'_, S>, events: &mut Vec<ShellEvent<S>>) {
        let palette = theme::palette(root.ctx());
        let geometry = self.meta.brand.geometry;
        egui::Panel::left("vn-rail")
            .resizable(false)
            .exact_size(geometry.sidebar_width)
            .frame(
                egui::Frame::new()
                    .fill(palette.surface)
                    .inner_margin(egui::Margin::ZERO),
            )
            .show(root, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                self.rail_foot(ui, &palette);

                let mut previous_group = "";
                for &screen in S::ALL {
                    if screen.group() != previous_group {
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            ui.add_space(18.0);
                            widgets::micro_label(ui, screen.group(), palette.text_4);
                        });
                        ui.add_space(2.0);
                        previous_group = screen.group();
                    }
                    let count = view.badges.and_then(|badges| badges(screen));
                    let selected = self.screen.as_str() == screen.slug();
                    let (_response, activated) = self.nav(ui, screen, selected, count);
                    if activated {
                        self.screen = dyn_screen::ScreenValue::of(screen);
                        events.push(ShellEvent::SetScreen(screen));
                    }
                }
            });
    }

    fn rail_foot(&self, ui: &mut Ui, palette: &theme::Palette) {
        let height = theme::theme(ui.ctx()).geometry.rail_foot;
        egui::Panel::bottom("vn-rail-foot")
            .exact_size(height)
            .frame(
                egui::Frame::new()
                    .fill(palette.surface)
                    .inner_margin(egui::Margin::symmetric(18, 12)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    icons::inline(ui, icons::Icon::Lock, 13.0, palette.ok);
                    ui.label(
                        RichText::new(self.labels.privacy)
                            .size(theme::CAPTION)
                            .color(palette.text_3),
                    );
                });
                ui.add_space(2.0);
                ui.label(
                    RichText::new(format!(
                        "v{} \u{00B7} {}",
                        self.meta.version, self.labels.telemetry
                    ))
                    .size(theme::CAPTION)
                    .color(palette.text_4),
                );
            });
    }

    fn nav(
        &self,
        ui: &mut Ui,
        screen: impl Screen,
        selected: bool,
        count: Option<usize>,
    ) -> (egui::Response, bool) {
        let palette = theme::palette(ui.ctx());
        let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::click());
        // A painted row is still a control: without this the accessibility tree has no
        // rail at all, and a screen reader reads the window as a title and a blank side.
        response
            .widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, screen.label()));
        // Sense::click makes the row focusable, so Tab reaches it. Enter and Space are the
        // two keys a button answers to; the pointer is the third.
        let activated = response.clicked()
            || (response.has_focus()
                && ui.input(|input| {
                    input.key_pressed(egui::Key::Enter) || input.key_pressed(egui::Key::Space)
                }));
        if selected {
            ui.painter()
                .rect_filled(rect, egui::CornerRadius::ZERO, palette.accent_bg);
            ui.painter().rect_filled(
                egui::Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())),
                egui::CornerRadius::ZERO,
                palette.accent,
            );
        } else if response.hovered() {
            ui.painter()
                .rect_filled(rect, egui::CornerRadius::ZERO, palette.surface_2);
        }
        let colour = if selected { palette.accent } else { palette.text_2 };
        icons::draw(
            ui.painter(),
            egui::Rect::from_min_size(
                egui::pos2(rect.left() + 18.0, rect.center().y - 7.5),
                Vec2::splat(15.0),
            ),
            if selected { palette.accent } else { palette.text_4 },
            screen.icon(),
        );
        ui.painter().text(
            egui::pos2(rect.left() + 43.0, rect.center().y),
            Align2::LEFT_CENTER,
            screen.label(),
            egui::FontId::proportional(13.0),
            colour,
        );
        if let Some(count) = count.filter(|count| *count > 0) {
            let galley = ui.painter().layout_no_wrap(
                count.to_string(),
                egui::FontId::proportional(theme::MICRO),
                palette.text_3,
            );
            let size = galley.size() + Vec2::new(14.0, 4.0);
            let badge = egui::Rect::from_min_size(
                egui::pos2(rect.right() - 18.0 - size.x, rect.center().y - size.y / 2.0),
                size,
            );
            ui.painter()
                .rect_filled(badge, egui::CornerRadius::same(10), palette.surface_3);
            ui.painter()
                .galley(badge.min + Vec2::new(7.0, 2.0), galley, palette.text_3);
        }
        // A focus ring is the only sign a keyboard user has that Tab landed here.
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect,
                egui::CornerRadius::ZERO,
                egui::Stroke::new(2.0, palette.accent),
                egui::StrokeKind::Inside,
            );
        }
        (response.on_hover_text(screen.subtitle()), activated)
    }

    fn content<A, S: Screen>(
        &mut self,
        root: &mut Ui,
        view: &View<'_, S>,
        page: &mut dyn FnMut(&mut Ui, S) -> Vec<A>,
    ) -> Vec<A> {
        let palette = theme::palette(root.ctx());
        let geometry = self.meta.brand.geometry;
        let screen = self.screen.as_str();
        let screen = S::from_slug(screen).unwrap_or_else(|| S::ALL[0]);
        let mut actions = Vec::new();
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(palette.bg)
                    .inner_margin(egui::Margin::symmetric(geometry.content_margin as i8, 16)),
            )
            .show(root, |ui| {
                let mut scroll = egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .id_salt(screen.slug());
                if self.reset_scroll > 0 {
                    scroll = scroll.vertical_scroll_offset(0.0);
                    self.reset_scroll -= 1;
                }
                scroll.show(ui, |ui| {
                    ui.set_max_width(ui.available_width().min(geometry.content_max_width));
                    self.page_header(ui, screen, view, &palette);
                    actions.extend(page(ui, screen));
                });
            });
        actions
    }

    fn page_header<S: Screen>(&self, ui: &mut Ui, screen: S, view: &View<'_, S>, palette: &theme::Palette) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(
                    RichText::new(screen.label())
                        .size(theme::PAGE_HEADING)
                        .family(vn_ui::fonts::semibold())
                        .color(palette.text),
                );
                ui.label(
                    RichText::new(screen.subtitle())
                        .size(theme::PAGE_SUBTITLE)
                        .color(palette.text_3),
                );
            });
            if let Some(tools) = view.header_tools {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.set_max_height(40.0);
                    tools(ui);
                });
            }
        });
        ui.add_space(10.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
        ui.painter().hline(
            rect.x_range(),
            rect.center().y,
            egui::Stroke::new(1.0, palette.border),
        );
        ui.add_space(16.0);
    }

    fn notice<S: Screen>(
        &self,
        context: &egui::Context,
        view: &View<'_, S>,
        events: &mut Vec<ShellEvent<S>>,
    ) {
        let Some(notice) = view.notice.as_ref() else {
            return;
        };
        let palette = theme::palette(context);
        let (foreground, background, border) = widget_tone(notice.tone, &palette);
        egui::Area::new(egui::Id::unique("vn-notice"))
            .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-18.0, -18.0))
            .order(egui::Order::Foreground)
            .show(context, |ui| {
                egui::Frame::new()
                    .fill(background)
                    .stroke(egui::Stroke::new(1.0, border))
                    .corner_radius(theme::radius())
                    .inner_margin(egui::Margin::symmetric(14, 10))
                    .show(ui, |ui| {
                        ui.set_max_width(420.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(&notice.text)
                                    .size(theme::BODY_SMALL)
                                    .color(foreground),
                            );
                            if widgets::chip(ui, false, self.labels.dismiss).clicked() {
                                events.push(ShellEvent::DismissNotice);
                            }
                        });
                    });
            });
    }

    fn keyboard<S: Screen>(&self, context: &egui::Context, screens: &'static [S]) -> Option<S> {
        let pressed = context.input(|input| {
            (1..=9).find(|number| input.modifiers.command && input.key_pressed(key_for(*number)))
        });
        pressed.and_then(|index| screens.get(index - 1).copied())
    }
}

fn key_for(number: usize) -> egui::Key {
    match number {
        1 => egui::Key::Num1,
        2 => egui::Key::Num2,
        3 => egui::Key::Num3,
        4 => egui::Key::Num4,
        5 => egui::Key::Num5,
        6 => egui::Key::Num6,
        7 => egui::Key::Num7,
        8 => egui::Key::Num8,
        _ => egui::Key::Num9,
    }
}

/// The foreground, background and border of a tone.
fn widget_tone(tone: Tone, palette: &theme::Palette) -> (egui::Color32, egui::Color32, egui::Color32) {
    widgets::colours(tone, palette)
}
