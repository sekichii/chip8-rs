use minifb::{Key, Window, WindowOptions, Scale};

pub struct WindowConfig {
	pub width: usize,
	pub height: usize,
	pub scale: Scale,
	pub target_fps: usize,
	pub fg_color: u32,
	pub bg_color: u32,
}

impl Default for WindowConfig {
	fn default() -> Self {
		Self {
			width: 64,
			height: 32,
			scale: Scale::X16,
			target_fps: 60,
			fg_color: 0x00FFFFFF,
			bg_color: 0x00000000
		}
	}
}

pub struct DisplayWindow {
	window: Window,
	config: WindowConfig,
	color_buffer: Vec<u32>,
}

impl DisplayWindow {
	pub fn new(title: &str, config: WindowConfig) -> Result<Self, minifb::Error> {
		let opts = WindowOptions {
			scale: config.scale,
			resize: false,
			..WindowOptions::default()
		};

		let mut window = Window::new(title, config.width, config.height, opts)?;
		window.set_target_fps(config.target_fps);

		let color_buffer = vec![config.bg_color; config.width * config.height];

		Ok(Self {
			window,
			config,
			color_buffer
		})
	}

	pub fn is_open(&self) -> bool {
		self.window.is_open() && !self.window.is_key_down(Key::Escape)
	}

	pub fn get_keys(&self) -> [bool; 16] {
        let mut keys = [false; 16];

        if self.window.is_key_down(Key::Key1) { keys[0x1] = true; }
        if self.window.is_key_down(Key::Key2) { keys[0x2] = true; }
        if self.window.is_key_down(Key::Key3) { keys[0x3] = true; }
        if self.window.is_key_down(Key::Key4) { keys[0xC] = true; }

        if self.window.is_key_down(Key::Q)    { keys[0x4] = true; }
        if self.window.is_key_down(Key::W)    { keys[0x5] = true; }
        if self.window.is_key_down(Key::E)    { keys[0x6] = true; }
        if self.window.is_key_down(Key::R)    { keys[0xD] = true; }

        if self.window.is_key_down(Key::A)    { keys[0x7] = true; }
        if self.window.is_key_down(Key::S)    { keys[0x8] = true; }
        if self.window.is_key_down(Key::D)    { keys[0x9] = true; }
        if self.window.is_key_down(Key::F)    { keys[0xE] = true; }

        if self.window.is_key_down(Key::Z)    { keys[0xA] = true; }
        if self.window.is_key_down(Key::X)    { keys[0x0] = true; }
        if self.window.is_key_down(Key::C)    { keys[0xB] = true; }
        if self.window.is_key_down(Key::V)    { keys[0xF] = true; }

        return keys;
    }

	pub fn render(&mut self, gfx: &[bool]) {
		for (i, &pixel) in gfx.iter().enumerate() {
			self.color_buffer[i] = if pixel {
				self.config.fg_color
			} else {
				self.config.bg_color
			}
		}

		self.window
			.update_with_buffer(&self.color_buffer, self.config.width, self.config.height)
			.expect("failed to update display buffer");
	}
}