//! 表示言語 (doc-1 §8.6): the language of the app's own words, Japanese or English. Resolved here
//! rather than in the screen, since the settings window's title and the notification area's menu are
//! made here and have to agree with it. The screen's words are in `src/lib/words/`.

/// What the settings hold: one of the two languages, or the OS's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Os,
    Japanese,
    English,
}

impl Choice {
    /// The choice `code` names in the settings, or `None` for one this version does not have.
    pub fn from_code(code: &str) -> Option<Choice> {
        match code {
            "auto" => Some(Choice::Os),
            "ja" => Some(Choice::Japanese),
            "en" => Some(Choice::English),
            _ => None,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Choice::Os => "auto",
            Choice::Japanese => "ja",
            Choice::English => "en",
        }
    }

    pub fn language(self) -> Language {
        match self {
            Choice::Os => os_language(),
            Choice::Japanese => Language::Japanese,
            Choice::English => Language::English,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Japanese,
    English,
}

impl Language {
    /// As the screen names it.
    pub fn code(self) -> &'static str {
        match self {
            Language::Japanese => "ja",
            Language::English => "en",
        }
    }

    pub fn settings_title(self) -> &'static str {
        match self {
            Language::Japanese => "設定",
            Language::English => "Settings",
        }
    }

    #[cfg(target_os = "windows")]
    pub fn tray_open(self) -> &'static str {
        match self {
            Language::Japanese => "開く",
            Language::English => "Open",
        }
    }

    #[cfg(target_os = "windows")]
    pub fn tray_quit(self) -> &'static str {
        match self {
            Language::Japanese => "終了",
            Language::English => "Exit",
        }
    }
}

/// Japanese on a Japanese OS and English on any other (2026-12-24 owner decision): who does not
/// read Japanese is likelier to read English, whatever their OS speaks.
#[cfg(target_os = "macos")]
fn os_language() -> Language {
    preferred_language().map_or(Language::English, |tag| from_tag(&tag))
}

/// The first of the languages the user put in order in System Settings, as a tag like `ja-JP`. Not
/// `NSLocale.currentLocale`, which answers with a language the bundle is localised in, and this one
/// has no localisations.
#[cfg(target_os = "macos")]
fn preferred_language() -> Option<String> {
    use std::ffi::{CStr, c_char};

    use objc2::rc::{Retained, autoreleasepool};
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};

    autoreleasepool(|_| {
        // SAFETY: `preferredLanguages` gives an NSArray of NSStrings, whose `firstObject` is nil
        // when it is empty. `UTF8String` stays valid while the pool does, and is copied inside it.
        unsafe {
            let languages: Retained<AnyObject> = msg_send![class!(NSLocale), preferredLanguages];
            let first: Option<Retained<AnyObject>> = msg_send![&*languages, firstObject];
            let first = first?;
            let tag: *const c_char = msg_send![&*first, UTF8String];
            (!tag.is_null()).then(|| CStr::from_ptr(tag).to_string_lossy().into_owned())
        }
    })
}

#[cfg(target_os = "macos")]
fn from_tag(tag: &str) -> Language {
    let primary = tag.split(['-', '_']).next().unwrap_or_default();
    if primary.eq_ignore_ascii_case("ja") {
        Language::Japanese
    } else {
        Language::English
    }
}

/// The language Windows shows its own screens in, rather than the regional format, which is often
/// left at another country's.
#[cfg(target_os = "windows")]
fn os_language() -> Language {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    // SAFETY: takes nothing and only reads the user's setting.
    from_langid(unsafe { GetUserDefaultUILanguage() })
}

/// A LANGID's low 10 bits are its primary language, the rest the region.
#[cfg(target_os = "windows")]
fn from_langid(langid: u16) -> Language {
    const LANG_JAPANESE: u16 = 0x11;
    if langid & 0x3ff == LANG_JAPANESE {
        Language::Japanese
    } else {
        Language::English
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn os_language() -> Language {
    Language::English
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_reads_back_from_its_code() {
        for choice in [Choice::Os, Choice::Japanese, Choice::English] {
            assert_eq!(Choice::from_code(choice.code()), Some(choice));
        }
        assert_eq!(Choice::from_code("fr"), None);
    }

    #[test]
    fn a_chosen_language_does_not_ask_the_os() {
        assert_eq!(Choice::Japanese.language(), Language::Japanese);
        assert_eq!(Choice::English.language(), Language::English);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn only_a_japanese_os_is_japanese() {
        for tag in ["ja", "ja-JP", "ja-NZ", "ja_JP"] {
            assert_eq!(from_tag(tag), Language::Japanese, "{tag}");
        }
        for tag in ["en-AU", "zh-Hans-CN", "jam-JM", "fr", ""] {
            assert_eq!(from_tag(tag), Language::English, "{tag}");
        }
        assert!(preferred_language().is_some());
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn only_a_japanese_os_is_japanese() {
        assert_eq!(from_langid(0x0411), Language::Japanese);
        for langid in [0x0409, 0x0809, 0x0804, 0x0412] {
            assert_eq!(from_langid(langid), Language::English, "{langid:#x}");
        }
    }
}
