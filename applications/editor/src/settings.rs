use std::{fs, io};

use crate::{
    editing::{IndentSettings, IndentStyle},
    storage::{config_path, save_atomic},
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WrapMode {
    #[default]
    Soft,
    Hard80,
    Hard100,
    Hard120,
}

impl WrapMode {
    pub const fn columns(self) -> Option<usize> {
        match self {
            Self::Soft => None,
            Self::Hard80 => Some(80),
            Self::Hard100 => Some(100),
            Self::Hard120 => Some(120),
        }
    }

    pub const fn selected(self) -> u32 {
        match self {
            Self::Soft => 0,
            Self::Hard80 => 1,
            Self::Hard100 => 2,
            Self::Hard120 => 3,
        }
    }

    pub const fn from_selected(selected: u32) -> Self {
        match selected {
            1 => Self::Hard80,
            2 => Self::Hard100,
            3 => Self::Hard120,
            _ => Self::Soft,
        }
    }

    const fn value(self) -> &'static str {
        match self {
            Self::Soft => "soft",
            Self::Hard80 => "hard-80",
            Self::Hard100 => "hard-100",
            Self::Hard120 => "hard-120",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProfileKind {
    Document,
    Code,
    Config,
    Dsl,
}

impl ProfileKind {
    const ALL: [Self; 4] = [Self::Document, Self::Code, Self::Config, Self::Dsl];

    const fn key(self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::Code => "code",
            Self::Config => "config",
            Self::Dsl => "dsl",
        }
    }

    fn from_key(key: &str) -> Option<Self> {
        match key {
            "document" => Some(Self::Document),
            "code" => Some(Self::Code),
            "config" => Some(Self::Config),
            "dsl" => Some(Self::Dsl),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EditorProfile {
    pub indent: IndentSettings,
    pub auto_indent: bool,
    pub wrap_mode: WrapMode,
}

impl Default for EditorProfile {
    fn default() -> Self {
        Self {
            indent: IndentSettings::default(),
            auto_indent: true,
            wrap_mode: WrapMode::Soft,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EditorSettings {
    pub show_line_numbers: bool,
    pub document: EditorProfile,
    pub code: EditorProfile,
    pub config: EditorProfile,
    pub dsl: EditorProfile,
}

impl Default for EditorSettings {
    fn default() -> Self {
        let profile = EditorProfile::default();
        Self {
            show_line_numbers: false,
            document: profile,
            code: profile,
            config: profile,
            dsl: profile,
        }
    }
}

impl EditorSettings {
    pub const fn profile(self, kind: ProfileKind) -> EditorProfile {
        match kind {
            ProfileKind::Document => self.document,
            ProfileKind::Code => self.code,
            ProfileKind::Config => self.config,
            ProfileKind::Dsl => self.dsl,
        }
    }

    pub fn set_profile(&mut self, kind: ProfileKind, profile: EditorProfile) {
        match kind {
            ProfileKind::Document => self.document = profile,
            ProfileKind::Code => self.code = profile,
            ProfileKind::Config => self.config = profile,
            ProfileKind::Dsl => self.dsl = profile,
        }
    }

    pub fn parse(source: &str) -> Self {
        let mut settings = Self::default();
        let mut legacy = EditorProfile::default();
        let mut has_profile_keys = false;
        for line in source.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let value = value.trim();
            if key == "show-line-numbers" {
                settings.show_line_numbers = value == "true";
                continue;
            }
            if let Some((profile_key, setting_key)) = key.split_once('.')
                && let Some(kind) = ProfileKind::from_key(profile_key)
            {
                has_profile_keys = true;
                let mut profile = settings.profile(kind);
                apply_setting(&mut profile, setting_key, value);
                settings.set_profile(kind, profile);
                continue;
            }
            apply_setting(&mut legacy, key, value);
        }
        if has_profile_keys {
            settings
        } else {
            Self {
                show_line_numbers: settings.show_line_numbers,
                document: legacy,
                code: legacy,
                config: legacy,
                dsl: legacy,
            }
        }
    }

    pub fn serialize(self) -> String {
        let mut output = format!(
            "format-version=3\nshow-line-numbers={}\n",
            self.show_line_numbers
        );
        for kind in ProfileKind::ALL {
            let profile = self.profile(kind);
            let style = match profile.indent.style {
                IndentStyle::Spaces => "spaces",
                IndentStyle::Tabs => "tabs",
            };
            output.push_str(&format!(
                "{}.auto-indent={}\n{}.wrap-mode={}\n{}.indent-style={style}\n{}.indent-width={}\n",
                kind.key(),
                profile.auto_indent,
                kind.key(),
                profile.wrap_mode.value(),
                kind.key(),
                kind.key(),
                profile.indent.width.clamp(1, 8),
            ));
        }
        output
    }

    pub fn load() -> Self {
        config_path()
            .and_then(|path| fs::read_to_string(path).ok())
            .map_or_else(Self::default, |source| Self::parse(&source))
    }

    pub fn save(self) -> io::Result<()> {
        let path = config_path().ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "no user configuration directory")
        })?;
        let parent = path
            .parent()
            .ok_or_else(|| io::Error::other("configuration path has no parent"))?;
        fs::create_dir_all(parent)?;
        save_atomic(&path, &self.serialize())
    }
}

fn apply_setting(profile: &mut EditorProfile, key: &str, value: &str) {
    match (key, value) {
        ("indent-style", "tabs") => profile.indent.style = IndentStyle::Tabs,
        ("indent-style", "spaces") => profile.indent.style = IndentStyle::Spaces,
        ("indent-width", value) => {
            if let Ok(width) = value.parse::<u8>() {
                profile.indent.width = width.clamp(1, 8);
            }
        }
        ("auto-indent", "true") => profile.auto_indent = true,
        ("auto-indent", "false") => profile.auto_indent = false,
        ("wrap-mode", "soft") => profile.wrap_mode = WrapMode::Soft,
        ("wrap-mode", "hard-80") => profile.wrap_mode = WrapMode::Hard80,
        ("wrap-mode", "hard-100") => profile.wrap_mode = WrapMode::Hard100,
        ("wrap-mode", "hard-120") => profile.wrap_mode = WrapMode::Hard120,
        // Old visual-width preferences migrate to Soft so loading a new build
        // never rewrites an existing document unexpectedly.
        ("line-wrapping", _) | ("wrap-width", _) => {}
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip_independent_mode_profiles() {
        let settings = EditorSettings {
            show_line_numbers: true,
            document: EditorProfile {
                wrap_mode: WrapMode::Hard80,
                ..EditorProfile::default()
            },
            code: EditorProfile {
                indent: IndentSettings {
                    style: IndentStyle::Tabs,
                    width: 7,
                },
                auto_indent: false,
                wrap_mode: WrapMode::Hard100,
            },
            ..EditorSettings::default()
        };
        assert_eq!(EditorSettings::parse(&settings.serialize()), settings);
    }

    #[test]
    fn legacy_global_settings_are_migrated_to_every_profile() {
        let settings = EditorSettings::parse(
            "show-line-numbers=true\nindent-style=tabs\nindent-width=3\nauto-indent=false\nwrap-mode=hard-120\n",
        );
        let expected = EditorProfile {
            indent: IndentSettings {
                style: IndentStyle::Tabs,
                width: 3,
            },
            auto_indent: false,
            wrap_mode: WrapMode::Hard120,
        };
        for kind in ProfileKind::ALL {
            assert_eq!(settings.profile(kind), expected);
        }
        assert!(settings.show_line_numbers);
    }

    #[test]
    fn malformed_values_fall_back_and_width_is_bounded() {
        let settings = EditorSettings::parse(
            "document.indent-style=unknown\ndocument.indent-width=99\nunrelated=value\n",
        );
        assert_eq!(settings.document.indent.style, IndentStyle::Spaces);
        assert_eq!(settings.document.indent.width, 8);
        assert_eq!(settings.document.wrap_mode, WrapMode::Soft);
    }
}
