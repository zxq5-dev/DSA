use egui_code_editor::ColorTheme;

pub const THEME: ColorTheme = ColorTheme {
    name: "Theme",
    dark: true,
    bg: "1b1b1b",
    cursor: "de5252",      // fg4
    selection: "28323B",   // bg2
    comments: "444444",    // gray1
    functions: "7CCCC7",   // green1
    keywords: "6C81E0",    // red1
    literals: "A3ABFF",    // fg1
    numerics: "8A46CF",    // purple1
    punctuation: "99C9C9", // orange1
    strs: "618c84",        // aqua1
    types: "B8B9D4",       // yellow1
    special: "de5252",     // blue1
};