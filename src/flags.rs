use flager::{Flag, Parser, new_flag};
use std::process;

pub struct Config {
	pub rom_path: String,
	pub fg_color: u32,
	pub bg_color: u32,
	pub ips: usize,
	pub fps: usize,
}

impl Config {
	pub fn parse() -> Self {
		let parser = Parser::new();

		let help_flag: Flag<bool> = new_flag!("-h", "--help")
            .help("display this help message")
            .default(false);

		let rom_flag: Flag::<String> = new_flag!("-r", "--rom")
			.mandatory()
			.help("the ROM file to run");

		let bg_color_flag: Flag::<u32> = new_flag!("-bg", "--bg-col")
			.help("the color of the background")
			.default(0x00000000);

		let fg_color_flag: Flag::<u32> = new_flag!("-fg", "--fg-col")
			.help("the color of the foreground")
			.default(0x00FFFFFF);

		let ips_flag: Flag::<usize> = new_flag!("-i", "--ips")
			.help("the amount of instructions the cpu shoud execute")
			.default(500);

		let fps_flag: Flag::<usize> = new_flag!("-f", "--fps")
			.help("the target fps")
			.default(60);

		if parser.parse_or_default(&help_flag) {
			Self::print_help();
			process::exit(1);
		}

		let rom_path = match parser.parse(&rom_flag) {
			Some(name) => name,
			None => {
				eprintln!("error: please provide a path to a ROM file!");
				eprintln!("usage: chip8 -r <rom_path>");
				process::exit(1);
			}
		};

		let bg_color = parser.parse_or_default(&bg_color_flag);
		let fg_color = parser.parse_or_default(&fg_color_flag);

		let ips = parser.parse_or_default(&ips_flag);
		let fps = parser.parse_or_default(&fps_flag);

		Self {
			rom_path,
			bg_color,
			fg_color,
			ips,
			fps
		}
	}

	pub fn print_help() {
		println!(
"CHIP-8 Emulator

Usage: chip8 -r <rom_path> [options]

Options:
  -h, --help       display help information
  -r, --rom        the ROM file to run (mandatory)
  -b, --bg-col     background color in hex (default: 0x00000000)
  -f, --fg-col     foreground color in hex (default: 0x00FFFFFF)
  -i, --ips        instructions executed per second (default: 500)
  -p, --fps        target frames per second (default: 60)"
        );
	}
}