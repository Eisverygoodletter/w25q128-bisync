#[bitfields::bitfield(u8)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct StatusRegisterOne {
    #[bits(access = ro)]
    pub busy: bool,
    /// Write enable latch
    #[bits(access = ro)]
    pub wel: bool,
    /// Block protect 0
    pub bp0: bool,
    /// Block protect 1
    pub bp1: bool,
    /// Block protect 2
    pub bp2: bool,
    /// Top/Bottom protect bit
    pub tb: bool,
    /// Sector protect bit
    pub sec: bool,
    /// Status register protect 0
    pub srp0: bool,
}

#[bitfields::bitfield(u8)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct StatusRegisterTwo {
    pub srp1: bool,
    pub qe: bool,
    #[bits(1)]
    _reserved: bool,
    lb1: bool,
    lb2: bool,
    lb3: bool,
    cmp: bool,
    #[bits(access = ro)]
    sus: bool,
}

#[bitfields::bitfield(u8)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct StatusRegisterThree {
    _reserved16: bool,
    _reserved17: bool,
    wps: bool,
    _reserved19: bool,
    _reserved20: bool,
    drv0: bool,
    drv1: bool,
    hold_rst: bool,
}
