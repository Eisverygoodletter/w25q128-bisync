#![no_std]
#![allow(clippy::duplicate_mod)]

pub mod registers;
#[path = "."]
pub mod synchronous {
    use bisync::synchronous::*;
    use embedded_hal as eh;
    mod inner;
    pub use inner::*;
}

#[path = "."]
pub mod asynchronous {
    use bisync::asynchronous::*;
    use embedded_hal_async as eh;
    mod inner;
    pub use inner::*;
}

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct W25Q128<SPI> {
    interface: SPI,
}

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct W25Q128Wrapper<SPI> {
    interface: W25Q128<SPI>,
}

impl<SPI: embedded_hal::spi::SpiDevice> W25Q128<SPI> {
    pub fn new_blocking(spi: SPI) -> Self {
        Self { interface: spi }
    }
}
impl<SPI: embedded_hal_async::spi::SpiDevice> W25Q128<SPI> {
    pub fn new_async(spi: SPI) -> Self {
        Self { interface: spi }
    }
}

impl<SPI: embedded_hal::spi::SpiDevice> W25Q128Wrapper<SPI> {
    pub fn new_blocking(spi: SPI) -> Self {
        Self {
            interface: W25Q128::new_blocking(spi),
        }
    }
}
impl<SPI: embedded_hal_async::spi::SpiDevice> W25Q128Wrapper<SPI> {
    pub fn new_async(spi: SPI) -> Self {
        Self {
            interface: W25Q128::new_async(spi),
        }
    }
}

#[repr(u8)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum InstructionCode {
    WriteEnable = 0x06,
    VolatileSRWriteEnable = 0x50,
    WriteDisable = 0x04,
    ReadStatusRegisterOne = 0x05,
    WriteStatusRegisterOne = 0x01,
    ReadStatusRegisterTwo = 0x35,
    WriteStatusRegisterTwo = 0x31,
    ReadStatusRegisterThree = 0x15,
    WriteStatusRegisterThree = 0x11,
    ChipErase = 0xC7, // 0x60 would also work?
    EraseProgramSuspend = 0x75,
    EraseProgramResume = 0x7A,
    PowerDown = 0xB9,
    ReleasePowerDownID = 0xAB,
    ManufacturerDeviceID = 0x90,
    JEDECID = 0x9F,
    GlobalBlockLock = 0x7E,
    GlobalBlockUnlock = 0x98,
    EnableReset = 0x66,
    ResetDevice = 0x99,
    ReadUniqueID = 0x4B,
    PageProgram = 0x02,
    SectorErase4KB = 0x20,
    BlockErase32KB = 0x52,
    BlockErase64KB = 0xD8,
    ReadData = 0x03,
    FastRead = 0x0B,
    ReadSFDP = 0x5A,
    EraseSecurityRegister = 0x44,
    ProgramSecurityRegister = 0x42,
    ReadSecurityRegister = 0x48,
    IndividualBlockLock = 0x36,
    IndividualBlockUnlock = 0x39,
    ReadBlockLock = 0x3D,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum W25Q128Error<SPIERROR> {
    SpiInduced(SPIERROR),
    WriteEnableFailed,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Copy)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FlashAddress(pub [u8; 3]);

impl FlashAddress {
    pub const fn from_bytes_offset(addr: u32) -> Self {
        FlashAddress([(addr >> 16) as u8, (addr >> 8) as u8, addr as u8])
    }
    pub const fn from_page_and_offset(page_number: u32, byte_offset: u32) -> Self {
        let address = page_number * 256 + byte_offset;
        Self::from_bytes_offset(address)
    }
    pub const fn is_page_aligned(self) -> bool {
        self.0[2] == 0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Copy, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DeviceId(pub u8);
