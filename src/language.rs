// Copyright (c) 2026 Pascal FROMAGER
// SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};
use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub enum Language {
    #[default]
    French,
    English,
    Spanish,
    SimplifiedChinese,
}

// Each task inherits the language of the window that started it.
thread_local! {
    static CURRENT: Cell<Language> = const { Cell::new(Language::French) };
}

impl Language {
    pub const ALL: [Self; 4] = [
        Self::French,
        Self::English,
        Self::Spanish,
        Self::SimplifiedChinese,
    ];
    pub fn current() -> Self {
        CURRENT.get()
    }

    pub fn activate(self) {
        CURRENT.set(self);
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::French => "Français",
            Self::English => "English",
            Self::Spanish => "Español",
            Self::SimplifiedChinese => "简体中文",
        }
    }
}

pub fn tr<'a>(fr: &'a str, en: &'a str, es: &'a str, zh: &'a str) -> &'a str {
    match Language::current() {
        Language::French => fr,
        Language::English => en,
        Language::Spanish => es,
        Language::SimplifiedChinese => zh,
    }
}
