//! Adding, changing and removing the password of the book.

use super::{buttons, question};
use crate::{
    i18n::tr,
    icons,
    theme::{Theme, mix},
    widgets,
};
use eframe::egui::{text_edit::TextEditState, *};
use loom_core::store::{self, StoreError};

/// A typed password. Its letters are wiped from memory as soon as it is not needed any more.
pub struct Secret(String);

impl Default for Secret {
    /// Room for every sensible password: a text that grows leaves copies behind.
    fn default() -> Self {
        Self(String::with_capacity(256))
    }
}
impl From<&str> for Secret {
    fn from(s: &str) -> Self {
        let mut new = Self::default();
        new.0.push_str(s);
        new
    }
}
impl Secret {
    pub fn as_str(&self) -> &str {
        &self.0
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
impl Drop for Secret {
    fn drop(&mut self) {
        let mut letters = std::mem::take(&mut self.0).into_bytes();
        letters.fill(0);
        // Keeps the compiler from leaving out a write that nobody reads.
        std::hint::black_box(&letters);
    }
}

/// An input for a password with a button that shows it.
pub fn secret_field(
    ui: &mut Ui,
    t: &Theme,
    name: &str,
    hint: &str,
    value: &mut Secret,
    show: &mut bool,
) -> Response {
    let edit = TextEdit::singleline(&mut value.0)
        .password(!*show)
        .hint_text(hint)
        .desired_width(f32::INFINITY)
        .margin(Margin { left: 10, right: 40, top: 7, bottom: 7 });
    let r = ui.add(edit);
    // egui keeps earlier versions of a text for undo.
    if let Some(mut state) = TextEditState::load(ui.ctx(), r.id) {
        state.clear_undoer();
        state.store(ui.ctx(), r.id);
    }
    r.widget_info(|| WidgetInfo::labeled(Role::PasswordInput, true, name));
    let eye = Rect::from_center_size(pos2(r.rect.right() - 20.0, r.rect.center().y), vec2(30.0, 30.0));
    ui.scope_builder(UiBuilder::new().max_rect(eye).id_salt((name, "show")), |ui| {
        let (icon, hint) =
            if *show { (icons::EYE_OFF, tr("Hide password")) } else { (icons::EYE, tr("Show password")) };
        if widgets::icon_button(ui, t, icon, hint, false).clicked() {
            *show = !*show;
        }
    });
    r
}

/// A new password, typed twice.
#[derive(Default)]
pub struct NewPassword {
    first: Secret,
    second: Secret,
    show: bool,
}

impl NewPassword {
    pub fn ui(&mut self, ui: &mut Ui, t: &Theme) {
        self.fields(ui, t);
        ui.add_space(6.0);
        warning(ui, t);
    }
    /// Without the warning about a forgotten password.
    pub fn fields(&mut self, ui: &mut Ui, t: &Theme) {
        widgets::section(ui, t, tr("Password"));
        secret_field(ui, t, tr("New password"), "", &mut self.first, &mut self.show);
        if !self.first.is_empty() {
            strength_line(ui, t, strength(self.first.as_str()));
        }
        widgets::section(ui, t, tr("The same password again"));
        secret_field(ui, t, tr("Repeat password"), "", &mut self.second, &mut self.show);
        if !self.first.as_str().starts_with(self.second.as_str()) {
            ui.label(widgets::text(tr("The two passwords are different."), 12.0, 500.0, t.danger));
        }
    }
    /// Fills in both fields with a password she has not typed, and shows it.
    pub fn set(&mut self, password: &str) {
        *self = Self { first: password.into(), second: password.into(), show: true };
    }
    pub fn is_empty(&self) -> bool {
        self.first.is_empty() && self.second.is_empty()
    }
    pub fn first(&self) -> &Secret {
        &self.first
    }
    /// Good enough for a file that others may get hold of and try for years.
    pub fn is_very_strong(&self) -> bool {
        strength(self.first.as_str()) == 3 && self.first.as_str().chars().count() >= LONG
    }
    pub fn ready(&self) -> bool {
        !self.first.is_empty() && self.first.as_str() == self.second.as_str()
    }
    pub fn take(&mut self) -> Secret {
        self.second = Secret::default();
        std::mem::take(&mut self.first)
    }
}

fn warning(ui: &mut Ui, t: &Theme) {
    let fill = mix(t.raised, t.danger, 0.08);
    Frame::new().fill(fill).corner_radius(10).inner_margin(12).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.label(widgets::text(tr("Nobody can recover a forgotten password."), 13.0, 600.0, t.danger));
        let body = tr(
            "Without it the book stays closed for good: for you, for us, for everyone. Write it down and keep it in a safe place.",
        );
        ui.label(widgets::text(body, 12.5, 400.0, t.text));
    });
}

/// Short ones are often a name and a year, which the guess below cannot know.
const LONG: usize = 16;

/// 0 is weak, 3 is strong. Only a rough guess from length and variety.
fn strength(password: &str) -> usize {
    let lower = password.to_lowercase();
    if ["password", "parola", "şifre", "sifre", "1234", "qwert", "storyloom"]
        .iter()
        .any(|w| lower.contains(w))
    {
        return 0;
    }
    let count = password.chars().count() as f32;
    let has = |f: fn(char) -> bool, n: f32| if password.chars().any(f) { n } else { 0.0 };
    let pool = has(char::is_lowercase, 26.0)
        + has(char::is_uppercase, 26.0)
        + has(|c| c.is_ascii_digit(), 10.0)
        + has(|c| !c.is_alphanumeric(), 20.0);
    let different = password.chars().collect::<std::collections::BTreeSet<_>>().len() as f32;
    // Repeated letters add little.
    let bits = different.mul_add(0.7, count * 0.3).min(count) * pool.max(2.0).log2();
    [36.0, 56.0, 70.0].iter().filter(|limit| bits >= **limit).count()
}

fn strength_line(ui: &mut Ui, t: &Theme, strength: usize) {
    let (word, color) = [
        (tr("Easy to guess. Three or four unusual words are better."), t.danger),
        (tr("Not bad. Longer is better."), t.accent),
        (tr("Good##password"), t.good),
        (tr("Very good##password"), t.good),
    ][strength];
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for i in 0..4 {
            let (rect, _) = ui.allocate_exact_size(vec2(22.0, 4.0), Sense::hover());
            ui.painter().rect_filled(rect, 2.0, if i <= strength { color } else { t.line });
        }
        ui.add_space(4.0);
        ui.label(widgets::text(word, 12.0, 450.0, t.muted));
    });
}

/// What the author wants. `None` stands for no password.
pub struct Request {
    pub old: Option<Secret>,
    pub new: Option<Secret>,
}

impl Request {
    /// The new key, if the old password fits the key of the book. Takes about half a second, so
    /// it belongs on another thread.
    pub fn key(self, now: Option<&store::Key>) -> Result<Option<store::Key>, StoreError> {
        let old = self.old.as_ref().map_or("", Secret::as_str);
        if now.is_some_and(|k| !k.opens_with(old)) {
            return Err(StoreError::WrongPassword);
        }
        Ok(self.new.map(|n| store::Key::new(n.as_str())))
    }
}

/// The dialog for the open book.
pub struct Password {
    /// The book has a password already.
    locked: bool,
    remove: bool,
    old: Secret,
    show_old: bool,
    new: NewPassword,
    pub error: Option<String>,
    pub waiting: bool,
    opened: bool,
}

impl Password {
    pub fn new(locked: bool) -> Self {
        Self {
            locked,
            remove: false,
            old: Secret::default(),
            show_old: false,
            new: NewPassword::default(),
            error: None,
            waiting: false,
            opened: false,
        }
    }

    /// Returns whether the dialog stays, and what to do.
    pub fn ui(&mut self, ctx: &Context, t: &Theme) -> (bool, Option<Request>) {
        let mut request = None;
        let mut stays = true;
        let shown = question(ctx, "password", 440.0, |ui| {
            let (head, body) = if self.locked {
                (
                    tr("Password of this book"),
                    tr("Change the password, or remove it so that the book opens without one."),
                )
            } else {
                (
                    tr("Protect this book with a password"),
                    tr(
                        "The whole book is encrypted, with its notes and pictures. It opens only with the password.",
                    ),
                )
            };
            ui.label(widgets::title(head, 20.0, t.text));
            ui.label(widgets::text(body, 13.5, 400.0, t.muted));
            ui.add_space(4.0);
            ui.add_enabled_ui(!self.waiting, |ui| self.fields(ui, t));
            if let Some(error) = &self.error {
                ui.label(widgets::text(error, 13.0, 500.0, t.danger));
            }
            let ready = if self.remove { !self.old.is_empty() } else { self.new.ready() }
                && (!self.locked || !self.old.is_empty());
            let enter = ready && ui.input(|i| i.key_pressed(Key::Enter));
            buttons(ui, |ui| {
                let label = match (self.locked, self.remove) {
                    (_, true) => tr("Remove password"),
                    (true, _) => tr("Change password"),
                    (false, _) => tr("Set password"),
                };
                let r = ui.add_enabled_ui(ready && !self.waiting, |ui| {
                    if self.remove {
                        widgets::danger(ui, t, icons::LOCK_OPEN, label)
                    } else {
                        widgets::primary(ui, t, icons::LOCK, label)
                    }
                });
                if (r.inner.clicked() || enter) && !self.waiting {
                    let old = self.locked.then(|| std::mem::take(&mut self.old));
                    let new = (!self.remove).then(|| self.new.take());
                    (request, self.waiting, self.error) = (Some(Request { old, new }), true, None);
                }
                if widgets::secondary(ui, t, "", tr("Cancel")).clicked() {
                    stays = false;
                }
                if self.waiting {
                    ui.add(Spinner::new().size(16.0).color(t.accent));
                }
            });
        });
        (stays && shown.is_some(), request)
    }

    fn fields(&mut self, ui: &mut Ui, t: &Theme) {
        if self.locked {
            let choices = [(false, "", tr("Change##verb")), (true, "", tr("Remove##verb"))];
            widgets::segmented(ui, t, &mut self.remove, &choices);
            widgets::section(ui, t, tr("Password until now"));
            let r = secret_field(ui, t, tr("Old password"), "", &mut self.old, &mut self.show_old);
            if !std::mem::replace(&mut self.opened, true) {
                r.request_focus();
            }
        }
        if !self.remove {
            self.new.ui(ui, t);
        }
        if self.locked {
            let note = tr("Earlier versions in the backups keep the password they were saved with.");
            ui.label(widgets::text(note, 12.0, 400.0, t.muted));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rough_guess_of_strength() {
        for (password, expected) in [
            ("", 0),
            ("kedi", 0),
            ("password123456!", 0),
            ("aaaaaaaaaaaaaa", 0),
            ("Deniz1987", 1),
            ("mavi kapı", 1),
            ("mavi kapı yağmur", 3),
            ("three dry anchors sing", 3),
        ] {
            assert_eq!(strength(password), expected, "{password}");
        }
    }

    #[test]
    fn only_the_old_password_gives_a_new_key() {
        let now = store::Key::new("ığdır");
        let ask = |old: Option<&str>, new: Option<&str>| {
            Request { old: old.map(Secret::from), new: new.map(Secret::from) }.key(Some(&now))
        };
        for wrong in [None, Some("igdir")] {
            assert!(matches!(ask(wrong, Some("yeni")), Err(StoreError::WrongPassword)));
        }
        assert!(matches!(ask(Some("ığdır"), None), Ok(None)));
        assert!(ask(Some("ığdır"), Some("yeni")).unwrap().unwrap().opens_with("yeni"));
        let first = Request { old: None, new: Some("ilk".into()) };
        assert!(first.key(None).unwrap().unwrap().opens_with("ilk"));
    }

    #[test]
    fn a_new_password_must_be_typed_twice() {
        let mut new = NewPassword::default();
        assert!(!new.ready());
        new.first = "ığdır".into();
        assert!(!new.ready());
        new.second = "igdir".into();
        assert!(!new.ready());
        new.second = "ığdır".into();
        assert!(new.ready());
        assert_eq!(new.take().as_str(), "ığdır");
        assert!(!new.ready() && new.second.is_empty());
    }
}
