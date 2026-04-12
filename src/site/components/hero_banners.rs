pub const BANNER_MAX_INDEX: u16 = 5;

pub fn banner_lines(index: u16) -> &'static [&'static str] {
    match index {
        1 => FIGLET_ASCII,
        2 => MINIMAL_ASCII,
        3 => BOX_DRAWING,
        4 => SHADED_ANSI,
        5 => BRAILLE_DOT,
        _ => UNICODE_BLOCK,
    }
}

pub const UNICODE_BLOCK: &[&str] = &[
    "█████╗  ██╗      ██████╗  ██╗  ██╗ ███████╗",
    "██╔══██╗ ██║     ██╔═══██╗ ██║ ██╔╝ ██╔════╝",
    "█████╔╝  ██║     ██║   ██║ █████╔╝  █████╗  ",
    "██╔══╝   ██║     ██║   ██║ ██╔═██╗  ██╔══╝  ",
    "██║      ███████╗╚██████╔╝ ██║  ██╗ ███████╗",
    "╚═╝      ╚══════╝ ╚═════╝  ╚═╝  ╚═╝ ╚══════╝",
];

pub const FIGLET_ASCII: &[&str] = &[
    " ____   _        ___   _  __ _____",
    "|  _ \\ | |      / _ \\ | |/ /| ____|",
    "| |_) || |     | | | || ' / |  _|  ",
    "|  __/ | |___  | |_| || . \\ | |___ ",
    "|_|    |_____|  \\___/ |_|\\_\\|_____|",
];

pub const MINIMAL_ASCII: &[&str] = &[
    "PPPP   L        OOO   K  K  EEEEE",
    "P   P  L       O   O  K K   E    ",
    "PPPP   L       O   O  KK    EEEE ",
    "P      L       O   O  K K   E    ",
    "P      LLLLL    OOO   K  K  EEEEE",
];

pub const BOX_DRAWING: &[&str] = &[
    "╔═══╗  ╔╗      ╔═══╗  ╔╗ ╔╗ ╔════╗",
    "║╔═╗║  ║║      ║╔═╗║  ║║╔╝  ║╔═══╝",
    "║╚═╝║  ║║      ║║ ║║  ║╚╝   ║╚══╗ ",
    "║╔══╝  ║║      ║║ ║║  ║╔╗   ║╔══╝ ",
    "║║     ║╚══╗   ║╚═╝║  ║║╚╗  ║╚═══╗",
    "╚╝     ╚═══╝   ╚═══╝  ╚╝ ╚╝ ╚════╝",
];

pub const SHADED_ANSI: &[&str] = &[
    "▓▓▓▓▓   ▓       ▓▓▓▓   ▓  ▓  ▓▓▓▓▓",
    "▓   ▓   ▓      ▓    ▓  ▓ ▓   ▓    ",
    "▓▓▓▓▓   ▓      ▓    ▓  ▓▓    ▓▓▓▓ ",
    "▓       ▓      ▓    ▓  ▓ ▓   ▓    ",
    "▓       ▓▓▓▓▓   ▓▓▓▓   ▓  ▓  ▓▓▓▓▓",
];

pub const BRAILLE_DOT: &[&str] = &[
    "⣿⣿⣿⡄ ⣿     ⣾⣿⣷  ⣿ ⣿  ⣿⣿⣿⣿",
    "⣿  ⣿ ⣿    ⣿  ⣿  ⣿⣾   ⣿    ",
    "⣿⣿⣿⠁ ⣿    ⣿  ⣿  ⣿⣇   ⣿⣿⣿ ",
    "⣿     ⣿    ⣿  ⣿  ⣿⢿   ⣿    ",
    "⣿     ⣿⣿⣿  ⣾⣿⣷  ⣿ ⣿  ⣿⣿⣿⣿",
];
