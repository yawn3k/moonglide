/// Unique device name (kept in sync with the Linux implementation).
#[allow(dead_code)]
pub const VIRTUAL_PAD_NAME: &str = "Moonglide Controller";

/// Descriptor fingerprint (kept in sync with the Linux implementation).
pub const VIRTUAL_PAD_BUTTONS: u32 = 15;
pub const VIRTUAL_PAD_AXES: u32 = 6;
pub const VIRTUAL_PAD_HATS: u32 = 0;

/// Windows has no uinput; the virtual pad is Linux-only for now.
pub struct VirtualPad;

impl VirtualPad {
	pub fn new() -> Result<Self, String> {
		Err("virtual controller output is only supported on Linux".to_string())
	}

	pub fn press(&mut self, _name: &str) -> Result<(), String> {
		Ok(())
	}

	pub fn release(&mut self, _name: &str) -> Result<(), String> {
		Ok(())
	}

	pub fn set_sticks(&mut self, _left: (f64, f64), _right: (f64, f64)) -> Result<(), String> {
		Ok(())
	}

	pub fn set_triggers(&mut self, _left: f64, _right: f64) -> Result<(), String> {
		Ok(())
	}

	pub fn synchronize(&mut self) -> Result<(), String> {
		Ok(())
	}
}
