/// Says which physics a lap was driven with, so that no two laps are compared whose cars drive differently.
///
/// It is the digest of the reference drives from when the driving last changed. `simlab/physics` drives them, and
/// writes this line: don't change it by hand.
pub const PHYSICS: u64 = 0x72a0_e1d9_7775_0054;
