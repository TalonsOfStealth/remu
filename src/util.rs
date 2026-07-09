use {
    std::{
        cell::Ref,
        cell::RefCell,
        cmp,
        fs::File,
        rc::Rc,
    },
    crate::types,
    rodio::Decoder,
};

pub fn key_to_path(music_nodes: &Vec<Rc<RefCell<types::MusicTreeNode>>>, key: &str, max_length: usize) -> String {
    let mut path: Vec<String> = Vec::new();
    let mut current_node: usize = 0;
    for c in key.chars() {
        current_node = match music_nodes[current_node].borrow().children.get(char_to_index(&c)) {
            Some(n) => *n,
            None    => {
                path.clear();
                path.push(String::from("\x1B[3;0")); // Set to null character
                break;
            },
        };
        path.push(music_nodes[current_node].borrow().name.clone()); 
        if music_nodes[current_node].borrow().children.len() != 0 { path.push(String::from("/")); }
    }
    let mut i: usize = 0;
    loop {
        if path.join("").len() <= max_length { break; }
        if i >= path.len() - 2 {
            let mut output: String = path.join("");
            output = format!("...{}", &output[(output.as_str().len() - max_length + 3)..]);
            return output; 
        }
        if !path[i].contains('/') {
            path[i].truncate(1);
        }
        i += 1;
    }

    path.join("")
}

pub fn key_to_node(music_nodes: &Vec<Rc<RefCell<types::MusicTreeNode>>>, key: &str) -> Result<usize, &'static str> {
    let mut current_node: usize = 0;
    for c in key.chars() {
        current_node = match music_nodes[current_node].borrow().children.get(char_to_index(&c)) {
            Some(n) => *n,
            None    => return Err("Invalid key, cannot get node"),
        }
    }
    Ok(current_node)
}

pub fn char_to_index(c: &char) -> usize {
    match c {
        '0' => 0,   '8' => 8,   'G' => 16,  'O' => 24,  'W' => 32,  'e' => 40,  'm' => 48,   'u' => 56,
        '1' => 1,   '9' => 9,   'H' => 17,  'P' => 25,  'X' => 33,  'f' => 41,  'n' => 49,   'v' => 57,
        '2' => 2,   'A' => 10,  'I' => 18,  'Q' => 26,  'Y' => 34,  'g' => 42,  'o' => 50,   'w' => 58,
        '3' => 3,   'B' => 11,  'J' => 19,  'R' => 27,  'Z' => 35,  'h' => 43,  'p' => 51,   'x' => 59,
        '4' => 4,   'C' => 12,  'K' => 20,  'S' => 28,  'a' => 36,  'i' => 44,  'q' => 52,   'y' => 60,
        '5' => 5,   'D' => 13,  'L' => 21,  'T' => 29,  'b' => 37,  'j' => 45,  'r' => 53,   'z' => 61,
        '6' => 6,   'E' => 14,  'M' => 22,  'U' => 30,  'c' => 38,  'k' => 46,  's' => 54,   '+' => 62,
        '7' => 7,   'F' => 15,  'N' => 23,  'V' => 31,  'd' => 39,  'l' => 47,  't' => 55,   '/' => 63,
        _   => 64,
    }
}

pub fn index_to_char(i: &usize) -> char {
    match i {
        0 => '0',   8  => '8',  16 => 'G',  24 => 'O',  32 => 'W',  40 => 'e',  48 => 'm',   56 => 'u',
        1 => '1',   9  => '9',  17 => 'H',  25 => 'P',  33 => 'X',  41 => 'f',  49 => 'n',   57 => 'v',
        2 => '2',   10 => 'A',  18 => 'I',  26 => 'Q',  34 => 'Y',  42 => 'g',  50 => 'o',   58 => 'w',
        3 => '3',   11 => 'B',  19 => 'J',  27 => 'R',  35 => 'Z',  43 => 'h',  51 => 'p',   59 => 'x',
        4 => '4',   12 => 'C',  20 => 'K',  28 => 'S',  36 => 'a',  44 => 'i',  52 => 'q',   60 => 'y',
        5 => '5',   13 => 'D',  21 => 'L',  29 => 'T',  37 => 'b',  45 => 'j',  53 => 'r',   61 => 'z',
        6 => '6',   14 => 'E',  22 => 'M',  30 => 'U',  38 => 'c',  46 => 'k',  54 => 's',   62 => '+',
        7 => '7',   15 => 'F',  23 => 'N',  31 => 'V',  39 => 'd',  47 => 'l',  55 => 't',   63 => '/',
        _ => '#',
    }

}

pub fn play_from_key(player: &rodio::Player, state: &mut types::AppState, music_nodes: &Vec<Rc<RefCell<types::MusicTreeNode>>>, new_key: String) {
    let node_index: usize = match key_to_node(music_nodes, new_key.as_str()) {
        Ok(x) => x,
        Err(_) => return,
    };
    let node: Ref<'_, types::MusicTreeNode> = music_nodes[node_index].borrow();
    let mut key: String;
    match node.children.len() {
        0 => {
            key = new_key;
            state.set_loop_one();
        },
        _ => {
            let mut files: Vec<usize> = Vec::new();
            for i in 0..cmp::min(node.children.len(), 64) {
                if music_nodes[node.children[i]].borrow().children.len() == 0 { files.push(i); }
            }
            if files.len() == 0 { return; }
            key = new_key;
            key.push(index_to_char(&files[rand::random_range(0..files.len())]));
            state.set_shuffle();
            state.set_loop_all();
        },
    }

    let mut current_node: usize = 0;
    let mut path: String = music_nodes[0].borrow().name.clone();
    path.push('/');
    for c in key.chars() {
        current_node = music_nodes[current_node].borrow().children[char_to_index(&c)];
        path += music_nodes[current_node].borrow().name.as_str();
        if music_nodes[current_node].borrow().children.len() != 0 { path.push('/'); }
    }

    let source = match Decoder::try_from(File::open(path).unwrap()) {
        Ok(x) => x,
        Err(_) => return,
    };
    state.playing_key = key;
    player.clear();
    player.append(source);
    player.play();
    state.set_playing();
}
