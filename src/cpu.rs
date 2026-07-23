pub struct Cpu {
	v: [u8; 16],
	i: u16,
	dt: u8,
	st: u8,
	pc: u16,
	sp: u8,
	s: [u16; 16],
	m: [u8; 4096],
	kb: [bool; 16],
	gfx: [bool; 64*32]
}

impl Cpu {
	pub fn execute(&mut self, opcode: u16) {
		let c = ((opcode & 0xF000) >> 12) as u8;
		let x = ((opcode & 0x0F00) >> 8) as usize;
		let y = ((opcode & 0x00F0) >> 4) as usize;
		let d = ((opcode & 0x000F)) as u8;

		match (c, x, y, d) {
			(0x0, 0x0, 0xE, 0x0) => { // CLS
				self.gfx.fill(false);
			},
			(0x0, 0x0, 0xE, 0xE) => { // RET
				self.pc = self.s[self.sp as usize];
				self.sp -= 1;
			},
			(0x1, _, _, _) => {
				self.pc = opcode & 0x0FFF;
			},
			(0x2, _, _, _) => {
				self.sp += 1;
				self.s[self.sp as usize] = self.pc;
				self.pc = opcode & 0x0FFF;
			},
			(0x3, x, _, _) => {
				if self.v[x] == (opcode & 0x00FF) as u8 {
					self.pc += 2;
				}
			},
			(0x4, x, _, _) => {
				if self.v[x] != (opcode & 0x00FF) as u8 {
					self.pc += 2;
				}
			},
			(0x5, x, y, 0x0) => {
				if self.v[x] == self.v[y] {
					self.pc += 2;
				}
			},
			(0x6, x, _, _) => {
				self.v[x] = (opcode & 0x00FF) as u8
			},
			(0x7, x, _, _) => {
				(self.v[x], _) = ((opcode & 0x00FF) as u8).overflowing_add(self.v[x]);
			},
			(0x8, x, y, 0x0) => {
				self.v[x] = self.v[y];
			},
			(0x8, x, y, 0x1) => {
				self.v[x] = self.v[y] | self.v[x];
			},
			(0x8, x, y, 0x2) => {
				self.v[x] = self.v[y] & self.v[x];
			},
			(0x8, x, y, 0x3) => {
				self.v[x] = self.v[y] ^ self.v[x];
			},
			(0x8, x, y, 0x4) => {
				let (value, overflow) = self.v[y].overflowing_add(self.v[x]);
				self.v[x] = value;
				self.v[0xF] = if overflow { 0x1 } else { 0x0 };
			},
			(0x8, x, y, 0x5) => {
				self.v[0xF] = if self.v[x] > self.v[y] { 0x1 } else { 0x0 };
				(self.v[x], _) = self.v[x].overflowing_sub(self.v[y]);
			},
			(0x8, x, _, 0x6) => {
				self.v[0xF] = if (self.v[x] & 0x80) != 0 { 0x1 } else { 0x0 };
				self.v[x] >>= 1;
			},
			(0x8, x, y, 0x7)  => {
				self.v[0xF] = if self.v[y] > self.v[x] { 0x1 } else { 0x0 };
				(self.v[x], _) = self.v[y].overflowing_sub(self.v[x]);
			},
			(0x8, x, _, 0xE) => {
				self.v[0xF] = if (self.v[x] & 0x80) != 0 { 0x1 } else { 0x0 };
				self.v[x] <<= 1;
			},
			(0x9, x, y, 0x0) => {
				if self.v[x] != self.v[y] {
					self.pc += 2;
				}
			},
			(0xA, _, _, _) => {
				self.i = opcode & 0x0FFF;
			},
			(0xB, _, _, _) => {
				self.pc = self.v[0x0] as u16 + opcode & 0x0FFF;
			},
			(0xC, x, _, _) => {
				self.v[x] = rand::random::<u8>() & (opcode as u8);
			},
			(0xD, x, y, d) => {
				let x_pos = (self.v[x] % 64) as usize;
				let y_pos = (self.v[y] % 32) as usize;

				let start = self.i as usize;
				let end = start + d as usize; 

				let slice = &self.m[start..end];
				self.v[0xF] = 0;

				for (row, &sprite_byte) in slice.iter().enumerate() {
					let current_y = y_pos + row;

					if current_y >= 32 {
						break;
					}

					for col in 0..8 {
						let current_x = x_pos + col;

						if current_x >= 64 {
							break;
						}

						let sprite_pixel = (sprite_byte & (0x80 >> col)) != 0;

						if sprite_pixel {
							let screen_idx = current_y * 64 + current_x;

							if self.gfx[screen_idx] {
								self.v[0xF] = 1;
							}

							self.gfx[screen_idx] ^= true;
						}
					}
				}
			},
			(0xE, x, 0x9, 0xE) => {
				if self.kb[self.v[x] as usize] {
					self.pc += 2;
				}
			},
			(0xE, x, 0xA, 0x1) => {
				if !self.kb[self.v[x] as usize] {
					self.pc += 2;
				}
			},
			(0xF, x, 0x0, 0x7) => {
				self.v[x] = self.dt;
			},
			(0xF, _, 0x0, 0xA) => {

			},
			(0xF, x, 0x1, 0x5) => {
				self.dt = self.v[x];
			},
			(0xF, x, 0x1, 0x8) => {
				self.st = self.v[x];
			},
			(0xF, x, 0x1, 0xE) => {
				self.i = self.i + self.v[x] as u16;
			},
			(0xF, x, 0x2, 0x9) => {
				let digit = self.v[x] & 0x0F; 
    			self.i = u16::from(digit * 5);
			},
			(0xF, x, 0x3, 0x3) => {
				let idx = self.i as usize;
				let mut val = self.v[x];

				self.m[idx + 2] = val % 10;
				val /= 10;
				self.m[idx + 1] = val % 10;
				val /= 10;
				self.m[idx] = val % 10;
			},
			(0xF, x, 0x5, 0x5) => {
				for idx in 0..=x {
					self.m[idx + self.i as usize] = self.v[idx];
				}
			},
			(0xF, x, 0x6, 0x5) => {
				for idx in 0..=x {
					self.v[idx] = self.m[idx + self.i as usize];
				}
			},
			_ => panic!(), //todo!("opcode {:04x}", opcode),
		}
	}

	pub fn cycle(&mut self) {
		let opcode = ((self.m[self.pc as usize] as u16) << 8)
							| self.m[(self.pc + 1) as usize] as u16;

		self.pc += 2;
		self.execute(opcode);
	}

	pub fn load(&mut self, buffer: &Vec<u8>) {
		let start = 0x0200;
		let end = start + buffer.len();

		self.m[start..end].copy_from_slice(&buffer);
	}

	pub fn gfx(&self) -> &[bool; 64 * 32] {
		&self.gfx
	}

	pub fn set_keys(&mut self, keys: [bool; 16]) {
        self.kb = keys;
    }
	
	pub fn dec_regs(&mut self) {
		if self.dt > 0 {
			self.dt -= 1;
		}
		
		if self.st > 0 {
			self.st -= 1;
		}
	}

	pub fn get_st(&self) -> u8 {
		return self.st;
	} 

	pub fn new() -> Cpu {
		let mut cpu = Cpu {
			v: [0; 16],
			i: 0,
			dt: 0,
			st: 0,
			pc: 0x0200,
			sp: 0,
			s: [0; 16],
			m: [0; 4096],
			kb: [false; 16],
			gfx: [false; 64*32]
		};

		cpu.m[0..80].copy_from_slice(&[
			0xF0, 0x90, 0x90, 0x90, 0xF0,
			0x20, 0x60, 0x20, 0x20, 0x70,
			0xF0, 0x10, 0xF0, 0x80, 0xF0,
			0xF0, 0x10, 0xF0, 0x10, 0xF0,
			0x90, 0x90, 0xF0, 0x10, 0x10,
			0xF0, 0x80, 0xF0, 0x10, 0xF0,
			0xF0, 0x80, 0xF0, 0x90, 0xF0,
			0xF0, 0x10, 0x20, 0x40, 0x40,
			0xF0, 0x90, 0xF0, 0x90, 0xF0,
			0xF0, 0x90, 0xF0, 0x10, 0xF0,
			0xF0, 0x90, 0xF0, 0x90, 0x90,
			0xE0, 0x90, 0xE0, 0x90, 0xE0,
			0xF0, 0x80, 0x80, 0x80, 0xF0,
			0xE0, 0x90, 0x90, 0x90, 0xE0,
			0xF0, 0x80, 0xF0, 0x80, 0xF0,
			0xF0, 0x80, 0xF0, 0x80, 0x80
		]);

		return cpu;
	}
}