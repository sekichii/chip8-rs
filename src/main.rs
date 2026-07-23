mod flags;
mod cpu;
mod window;
mod audio;

use flags::Config;
use window::{DisplayWindow, WindowConfig};
use audio::AudioConfig;
use cpu::Cpu;

use std::fs::File;
use std::io::Read;
use std::process;

fn main() {
	let conf = Config::parse();

    let mut file = match File::open(&conf.rom_path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("error opening file '{}': {}", conf.rom_path, e);
            process::exit(1);
        }
    };

    let mut buffer = Vec::new();
    if let Err(e) = file.read_to_end(&mut buffer) {
        eprintln!("Error reading file '{}': {}", conf.rom_path, e);
        process::exit(1);
    }

	let mut cpu = Cpu::new();
	cpu.load(&buffer);

	let config = WindowConfig {
	    bg_color: conf.bg_color,
	    fg_color: conf.fg_color,
	    ..WindowConfig::default()
	};

	let mut display = DisplayWindow::new("Chip 8 Emulator", config)
		.unwrap_or_else(|e| panic!("failed to initialize window: {e}"));

	let mut audio = AudioConfig::new(440.0);

	while display.is_open() {
		let keys = display.get_keys();
		cpu.set_keys(keys);

		for _ in 0..(conf.ips / conf.fps) {
			cpu.cycle();
		}

		cpu.dec_regs();
		display.render(cpu.gfx());

		let st = cpu.get_st();
		audio.play(st);
	}
}
