pub const PLAY_BIT:         u8 = 0b00000001_u8;
pub const LOOP_MODE_BIT:    u8 = 0b00000010_u8;
pub const LOOP_BIT:         u8 = 0b00000100_u8;
pub const SHUFFLE_BIT:      u8 = 0b00001000_u8;
// pub const UNUSED_BIT:    u8 = 0b00010000_u8;
// pub const UNUSED_BIT:    u8 = 0b00100000_u8;
// pub const UNUSED_BIT:    u8 = 0b01000000_u8;
// pub const UNUSED_BIT:    u8 = 0b10000000_u8;

pub const SELECT_CHAR:  char = '>';
pub const SHUFFLE_CHAR: char = '?';
pub const PLAY_CHAR:    char = ' ';
pub const LOOP_CHAR:    char = '&';

// Maps to Ctrl + R
pub const LOOP_BIND:    char = '\u{0012}';
// Maps to CTRL + S
pub const SHUFFLE_BIND: char = '\u{0013}';

pub const NON_UTF_FILE_ERROR: &str = "One or more files contain non UTF-8 characters.";

// Default config file
pub const CONFIG_DEFAULT: &str = 
r#"# This is the default config, it was generated because no config existed. If a key is missing, it will default to the pregenerated values

# The path to the directory containing the music you want REMU to see. Use / as separator
music_path = ""

# When true: Start the program in shuffle mode
start_shuffle = true

# The loop mode to start in. 0 and 1: No loop. 2: Loop one. 3: Loop all
start_loop_mode = 0

# The maximim number of screen refreshes in a second.
refresh_rate = 10

"#;
