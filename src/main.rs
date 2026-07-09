use {
    std::{
        cell::{
            Ref,
            RefCell,
        },
        cmp,
        env,
        ffi::OsStr,
        fs,
        io::{
            self,
            Write,
        },
        path::Path,
        rc::Rc,
        sync::mpsc::{
            self,
            Receiver,
            TryRecvError,
        },
        thread,
        time,
    },
    config::Config,
    console::{
        Key,
        Term,
    },
    rodio,
};

#[path = "./constants.rs"]  mod constants;
#[path = "./util.rs"]       mod util;
#[path = "./types.rs"]      mod types;

fn main() {
    
    println!("Loading config...");

    // Find config location. Will only work with XDG, fix later?
    let config_dir: String = match env::var("XDG_CONFIG_HOME") {
        Ok(path) => path + "/remu/",
        Err(_) => String::from("remu_config/"),
    };

    // Create config file if none exists
    let _ = fs::create_dir_all(&config_dir);
    match fs::File::create_new(format!("{}config.toml", config_dir)) {
        Ok(mut file) => file.write_all(constants::CONFIG_DEFAULT.as_bytes()).unwrap(),
        Err(_) => (),
    }

    // Load config
    let config = Config::builder()
        .add_source(config::File::with_name(format!("{}config", config_dir).as_str()))
        // Set defaults in case of missing keys
        .set_default("music_path", "").unwrap()
        .set_default("start_shuffle", true).unwrap()
        .set_default("start_loop_mode", 0).unwrap()
        .set_default("refresh_rate", 10).unwrap()
        .build()
        .unwrap();
    let music_path: &str = &config.get_string("music_path").unwrap();
    let start_play_mode: u8 = 
        (config.get_bool("start_shuffle").unwrap() as u8) << 3 |
        (config.get_int("start_loop_mode").unwrap() as u8) << 1;
    let wait_time:time::Duration = time::Duration::from_millis(1000 / config.get_int("refresh_rate").unwrap() as u64);

    // Handle config errors
    if music_path == "" {
        panic!("music_path is not set. Please edit {}config.toml, and supply a path to a folder containing audio files.", config_dir)
    } else if !Path::new(music_path).is_dir() {
        panic!("music_path is not a valid directory.")
    }
    assert!((0..=3).contains(&config.get_int("start_loop_mode").unwrap()), "start_loop_mode must be between 0 and 3 inclusive");
    
    println!("Fetching music list...");

    // Initialize music tree
    let music_root: Rc<RefCell<types::MusicTreeNode>> = types::MusicTreeNode::new(music_path.to_string());
    let mut music_nodes: Vec<Rc<RefCell<types::MusicTreeNode>>> = Vec::new();
    music_nodes.push(music_root);


    // Initialize music player
    let handle = rodio::DeviceSinkBuilder::open_default_sink().expect("open default audio stream");
    let player = rodio::Player::connect_new(&handle.mixer());

    // Crawl music path to fill tree
    scan_dir(Path::new(music_path), &mut music_nodes, 0).unwrap();
    
    // Start listening to input
    let input_channel = spawn_input_channel();
    

    // Start proper UI
    let term: console::Term = Term::stdout();
    let mut state: types::AppState = types::AppState::new(String::new(), 0, String::new(), start_play_mode);
    let _ = term.clear_screen();
    loop {
        loop {
            match input_channel.try_recv() {
                Ok(k) => {
                    state.cursor_offset = k.offset;
                    let mut key: String = k.key;
                    state.working_key = match key.pop() {
                        Some(constants::SELECT_CHAR) => {
                            util::play_from_key(&player, &mut state, &music_nodes, key.clone());
                            key
                        },
                        Some(constants::SHUFFLE_CHAR) => {
                            state.toggle_shuffle();
                            key
                        },
                        Some(constants::PLAY_CHAR) => {
                            if state.playing_key != String::new() {
                                state.toggle_playing();
                                match state.play_mode & constants::PLAY_BIT {
                                    0 => player.pause(),
                                    _ => player.play(),
                                }
                            }
                            key
                        },
                        Some(constants::LOOP_CHAR) => {
                            state.cycle_loop();
                            key
                        },
                        Some(x) => {
                            key.push(x);
                            key
                        },
                        None => String::new(),
                    };
                },
                Err(TryRecvError::Disconnected) => panic!("Lost connection with input listener"),
                Err(TryRecvError::Empty) => break,
            };
        }
        if player.empty() && !state.playing_key.is_empty() {
            let mut key: String = state.playing_key.clone();
            match state.play_mode & (constants::LOOP_BIT | constants::LOOP_MODE_BIT) {
                constants::LOOP_BIT => util::play_from_key(&player, &mut state, &music_nodes, key),
                constants::LOOP_MODE_BIT | 0 => {
                    if state.play_mode & constants::SHUFFLE_BIT != 0 {
                        key.pop();
                        util::play_from_key(&player, &mut state, &music_nodes, key)
                    } else {
                        state.reset_playing();
                    }
                },
                _ => {
                    if state.play_mode & constants::SHUFFLE_BIT != 0 {
                        key.pop();
                    }
                    util::play_from_key(&player, &mut state, &music_nodes, key);
                    state.set_loop_all();
                },
            }
        }
        draw_ui(&mut music_nodes, &term, &state).unwrap();
        thread::sleep(wait_time);
    }
}

fn draw_ui(music_nodes: &mut Vec<Rc<RefCell<types::MusicTreeNode>>>, term: &console::Term, state: &types::AppState) -> io::Result<()> {
    let size: (u16, u16) = match term.size_checked() {
        Some((y, x)) => (y, x),
        None => (7,19)
    };
    // If display is too small, don't render, but don't crash
    if size.0 < 7 || size.1 < 19 { return Ok(()); }
    let path: String = util::key_to_path(music_nodes, state.working_key.as_str(), size.1.into());
    
    term.clear_screen()?;

    // Now playing
    let title_bar: String = format!("REMU {} {} {}: {}",
        match state.play_mode & constants::SHUFFLE_BIT {
            0 => '󰒞',
            _ => '',
        },
        match state.play_mode & constants::PLAY_BIT {
            0 => '',
            _ => '󰐊',
        },
        match state.play_mode & (constants::LOOP_BIT | constants::LOOP_MODE_BIT) {
            constants::LOOP_BIT => '󰑘',
            constants::LOOP_MODE_BIT | 0 => '󰑗',
            _ => '󰑖',
        },
        util::key_to_path(music_nodes, state.playing_key.as_str(), (size.1 - 12).into()),
    );
    term.set_title(title_bar.as_str());
    term.write_line(title_bar.as_str())?;
    term.move_cursor_down(1)?;

    //Ensure path was found
    if path != "\x1B[3;0" {
        // Print working Dir
        term.write_line(path.as_str())?;

        // Print key codes
        term.move_cursor_down(2)?;
        let code_lines: u16 = size.0 - 6;
        let node_index: usize = util::key_to_node(music_nodes, state.working_key.as_str()).unwrap();
        let node: Ref<'_, types::MusicTreeNode> = music_nodes[node_index].borrow();
        let mut column: usize = 0;
        let last_column: usize = (size.1 as usize - 13) / 22;
        let mut shrink: usize = if last_column == 0 {
            match 22_usize.checked_sub(1 + size.1 as usize) {
                Some(x) => x,
                None    => 0,
            }
        } else { 0 };
        for i in 0..cmp::min(node.children.len(), 64) {
            let child: Ref<'_, types::MusicTreeNode> = music_nodes[node.children[i]].borrow();

            term.move_cursor_right(column * 22)?;
            if child.children.len() == 0 {
                // Print for file
                if child.name.as_str().len() > 16 - shrink {
                    let mut stem: String = Path::new(child.name.as_str()).file_stem().unwrap().to_str().unwrap().to_string();
                    let extension: String = Path::new(child.name.as_str()).extension().unwrap().to_str().unwrap().to_string();
                    stem.truncate(13 - extension.as_str().len() - shrink);
                    term.write_line(format!("{}: ./{}...{}", util::index_to_char(&(i as usize)), stem, extension).as_str())?;
                } else {
                    term.write_line(format!("{}: ./{}", util::index_to_char(&(i as usize)), child.name).as_str())?;
                }
            } else {
                // Print for directory
                if child.name.as_str().len() > 15 - shrink {
                    let mut name: String = child.name.clone();
                    name.truncate(12 - shrink);
                    term.write_line(format!("{}: ./{}.../", util::index_to_char(&(i as usize)), name).as_str())?;
                } else {
                    term.write_line(format!("{}: ./{}/", util::index_to_char(&(i as usize)), child.name).as_str())?;
                }
            }
            if i as u16 % code_lines >= code_lines - 1 {
                if i < cmp::min(node.children.len(), 64) - 1 {
                    if column == last_column {
                        term.move_cursor_right(column * 22)?;
                        print!("   ...");
                        io::stdout().flush().unwrap();
                        break;
                    }
                    term.move_cursor_to(0, 5)?;
                    column += 1;
                    if column == last_column {
                        shrink = match ((column + 1) * 22).checked_sub(1 + size.1 as usize) {
                            Some(x) => x,
                            None    => 0,
                        };
                    }
                }
            }
        }
        if node.children.len() >= 64 && (last_column as u16 + 1) * code_lines >= 64 {
            term.move_cursor_right(column * 22)?;
            print!("   ...");
            io::stdout().flush().unwrap();
        }
    } else {
        // Print key error
        term.write_line("ERROR: Invalid Key")?;
    }

    term.move_cursor_to(0,3)?;
    print!("{}", state.working_key.as_str());
    io::stdout().flush().unwrap();
    term.move_cursor_left(state.cursor_offset)?;

    Ok(())
}

fn scan_dir(dir: &Path, music_nodes: &mut Vec<Rc<RefCell<types::MusicTreeNode>>>, address: usize) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            if path.read_dir()?.count() != 0 {
                // Add node for dir
                music_nodes.push(types::MusicTreeNode::new(path.file_name().unwrap().to_str().expect(constants::NON_UTF_FILE_ERROR).to_string()));
                let node_count: usize = music_nodes.len();
                // Mark as child
                music_nodes[address].borrow_mut().children.push(music_nodes.len() - 1);
                // Recurse through directory
                scan_dir(&path, music_nodes, music_nodes.len() - 1)?;
                // If node count hasn't changed, there is nothing of intrest in this dir
                if node_count == music_nodes.len() {
                    music_nodes.pop();
                    music_nodes[address].borrow_mut().children.pop();
                }
            }
        } else if !path.extension().is_none_or(|x: &OsStr| 
            x.to_str().expect(constants::NON_UTF_FILE_ERROR).to_lowercase().as_str() != "flac" &&
            x.to_str().expect(constants::NON_UTF_FILE_ERROR).to_lowercase().as_str() != "mp3"  &&
            x.to_str().expect(constants::NON_UTF_FILE_ERROR).to_lowercase().as_str() != "aac"  &&
            x.to_str().expect(constants::NON_UTF_FILE_ERROR).to_lowercase().as_str() != "ogg"  &&
            x.to_str().expect(constants::NON_UTF_FILE_ERROR).to_lowercase().as_str() != "pcm"  &&
            x.to_str().expect(constants::NON_UTF_FILE_ERROR).to_lowercase().as_str() != "wav"
        ) { // Ensure file is valid audio
            // Add node for file
            music_nodes.push(types::MusicTreeNode::new(path.file_name().unwrap().to_str().expect(constants::NON_UTF_FILE_ERROR).to_string()));
            // Mark as child
            music_nodes[address].borrow_mut().children.push(music_nodes.len() - 1);
        }
    }
    
    // Sort children alphabetically
    music_nodes[address].borrow_mut().children.sort_by_key(|w: &usize| music_nodes[*w].borrow().name.clone());

    Ok(())
}

fn spawn_input_channel() -> Receiver<types::KeyState> {
    let (send, recv) = mpsc::channel::<types::KeyState>();
    thread::spawn(move || {
        let term: console::Term = Term::stdout();
        let mut key: String = String::new();
        let mut offset: usize = 0;
        loop {
            match term.read_key().unwrap() {
                Key::Enter => key.push(constants::SELECT_CHAR),
                Key::Backspace => 
                    if offset == 0 {
                        key.pop();
                    } else if offset < key.as_str().len() {
                        key.remove(key.as_str().len() - offset - 1);
                    },
                Key::Del => 
                    if offset != 0 {
                        key.remove(key.as_str().len() - offset);
                        offset -= 1
                    },
                Key::ArrowLeft => if offset < key.as_str().len() { offset += 1; },
                Key::ArrowRight => if offset > 0 { offset -= 1; },
                Key::End => offset = 0,
                Key::Home => offset = key.as_str().len(),
                Key::Char(c) => match c {
                    '0'..='9' | 'A'..='Z' | 'a'..='z' | '+' | '/' =>
                        if offset == 0 {
                            key.push(c);
                        } else {
                            key.insert(key.as_str().len() - offset, c);
                        },
                    ' ' => key.push(constants::PLAY_CHAR),
                    constants::LOOP_BIND => key.push(constants::LOOP_CHAR),
                    constants::SHUFFLE_BIND => key.push(constants::SHUFFLE_CHAR),
                    _ => (),
                },
                _ => (),
            };
            send.send(types::KeyState::new(&key, offset)).unwrap();
            key = key.replace(&[
                constants::SELECT_CHAR,
                constants::SHUFFLE_CHAR,
                constants::PLAY_CHAR,
                constants::LOOP_CHAR
            ][..], "");
        }
    });
    recv
}

