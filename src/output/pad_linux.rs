use uinput::event::absolute::Position;
use uinput::event::controller::{DPad, GamePad};

/// Device name. SDL maps the Xbox 360 IDs to the mapped name "Xbox 360 Controller",
/// so the pad is filtered by its descriptor fingerprint instead (see below).
pub const VIRTUAL_PAD_NAME: &str = "Moonglide Controller";

/// Descriptor fingerprint used to keep SDL from ingesting our own pad:
/// 11 gamepad buttons + 4 d-pad buttons, six axes (X/Y/RX/RY/Z/RZ), no hats.
/// A real Xbox 360 pad exposes 11 buttons, so it never matches.
pub const VIRTUAL_PAD_BUTTONS: u32 = 15;
pub const VIRTUAL_PAD_AXES: u32 = 6;
pub const VIRTUAL_PAD_HATS: u32 = 0;

const MAX_AXIS: f64 = 32767.0;

fn button_from_name(name: &str) -> Option<GamePad> {
	match name {
		"a" => Some(GamePad::South),
		"b" => Some(GamePad::East),
		"x" => Some(GamePad::North),
		"y" => Some(GamePad::West),
		"left_shoulder" => Some(GamePad::TL),
		"right_shoulder" => Some(GamePad::TR),
		"back" => Some(GamePad::Select),
		"start" => Some(GamePad::Start),
		"guide" => Some(GamePad::Mode),
		"left_stick" => Some(GamePad::ThumbL),
		"right_stick" => Some(GamePad::ThumbR),
		_ => None,
	}
}

fn dpad_from_name(name: &str) -> Option<DPad> {
	match name {
		"dpad_up" => Some(DPad::Up),
		"dpad_down" => Some(DPad::Down),
		"dpad_left" => Some(DPad::Left),
		"dpad_right" => Some(DPad::Right),
		_ => None,
	}
}

fn clamp_axis(v: f64) -> i32 {
	v.clamp(-MAX_AXIS, MAX_AXIS) as i32
}

fn clamp_trigger(v: f64) -> i32 {
	v.clamp(0.0, 255.0) as i32
}

/// Virtual Xbox 360 controller (uinput, Linux only).
pub struct VirtualPad {
	device: uinput::Device,
}

impl VirtualPad {
	pub fn new() -> Result<Self, String> {
		let mut builder = uinput::default().map_err(|e| format!("open uinput: {}", e))?;
		builder = builder
			.name(VIRTUAL_PAD_NAME)
			.map_err(|e| format!("set name: {}", e))?;
		// Xbox 360 pad identity so SDL/games map it correctly.
		builder = builder.bus(0x03).vendor(0x045e).product(0x028e).version(0x0114);

		for gp in [
			GamePad::South, GamePad::East, GamePad::North, GamePad::West,
			GamePad::TL, GamePad::TR,
			GamePad::Select, GamePad::Start, GamePad::Mode,
			GamePad::ThumbL, GamePad::ThumbR,
		] {
			builder = builder
				.event(gp)
				.map_err(|e| format!("enable {:?}: {}", gp, e))?;
		}
		for dp in [DPad::Up, DPad::Down, DPad::Left, DPad::Right] {
			builder = builder
				.event(dp)
				.map_err(|e| format!("enable {:?}: {}", dp, e))?;
		}

		// Sticks: full signed range.
		for pos in [Position::X, Position::Y, Position::RX, Position::RY] {
			builder = builder
				.event(pos)
				.map_err(|e| format!("enable {:?}: {}", pos, e))?
				.min(-32768)
				.max(32767);
		}
		// Triggers: 0..255 like a real 360 pad (ABS_Z / ABS_RZ).
		for pos in [Position::Z, Position::RZ] {
			builder = builder
				.event(pos)
				.map_err(|e| format!("enable {:?}: {}", pos, e))?
				.min(0)
				.max(255);
		}

		let device = builder.create().map_err(|e| format!("create device: {}", e))?;
		Ok(Self { device })
	}

	pub fn press(&mut self, name: &str) -> Result<(), String> {
		if let Some(btn) = button_from_name(name) {
			return self
				.device
				.press(&btn)
				.map_err(|e| format!("press {}: {}", name, e));
		}
		if let Some(dp) = dpad_from_name(name) {
			return self
				.device
				.press(&dp)
				.map_err(|e| format!("press {}: {}", name, e));
		}
		match name {
			"left_trigger" => self.set_axis(&Position::Z, 255),
			"right_trigger" => self.set_axis(&Position::RZ, 255),
			_ => Ok(()),
		}
	}

	pub fn release(&mut self, name: &str) -> Result<(), String> {
		if let Some(btn) = button_from_name(name) {
			return self
				.device
				.release(&btn)
				.map_err(|e| format!("release {}: {}", name, e));
		}
		if let Some(dp) = dpad_from_name(name) {
			return self
				.device
				.release(&dp)
				.map_err(|e| format!("release {}: {}", name, e));
		}
		match name {
			"left_trigger" => self.set_axis(&Position::Z, 0),
			"right_trigger" => self.set_axis(&Position::RZ, 0),
			_ => Ok(()),
		}
	}

	fn set_axis(&mut self, pos: &Position, value: i32) -> Result<(), String> {
		self.device
			.position(pos, value)
			.map_err(|e| format!("set {:?}: {}", pos, e))
	}

	/// Forward stick axes, in Lua space (Y positive = up); evdev Y is positive = down.
	pub fn set_sticks(&mut self, left: (f64, f64), right: (f64, f64)) -> Result<(), String> {
		self.set_axis(&Position::X, clamp_axis(left.0))?;
		self.set_axis(&Position::Y, clamp_axis(-left.1))?;
		self.set_axis(&Position::RX, clamp_axis(right.0))?;
		self.set_axis(&Position::RY, clamp_axis(-right.1))
	}

	/// Trigger values in 0..255.
	pub fn set_triggers(&mut self, left: f64, right: f64) -> Result<(), String> {
		self.set_axis(&Position::Z, clamp_trigger(left))?;
		self.set_axis(&Position::RZ, clamp_trigger(right))
	}

	pub fn synchronize(&mut self) -> Result<(), String> {
		self.device
			.synchronize()
			.map_err(|e| format!("sync: {}", e))
	}
}
