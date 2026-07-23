use rodio::{Player};
use rodio::source::{SineWave};

pub struct AudioConfig {
	player: Player,
}

impl AudioConfig {
	pub fn new(freq: f32) -> AudioConfig {
		let sink = rodio::DeviceSinkBuilder::open_default_sink()
			.expect("failed to get a sink to the device's sound device");

		let player = rodio::Player::connect_new(&sink.mixer());
		let source = SineWave::new(freq);
		player.append(source);

		AudioConfig {
			player: player,
		}
	}

	pub fn play(&mut self, sound_timer: u8) {
		if sound_timer > 0 {
			self.player.play();
		} else {
			if self.player.is_paused() {
				return;
			}

			self.player.pause();
		}
	}
}