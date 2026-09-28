#![allow(unused_imports)]
use crate::{
    DeviceId, FlashAddress, InstructionCode, W25Q128, W25Q128Error, W25Q128Wrapper,
    registers::{StatusRegisterOne, StatusRegisterThree, StatusRegisterTwo},
};

use super::{ASYNC, SYNC, bisync, eh, only_async, only_sync};
use eh::spi::Operation;

#[bisync]
#[allow(async_fn_in_trait)]
pub trait W25Q128Driver {
    type Error;
    async fn write_enable(&mut self) -> Result<(), Self::Error>;
    async fn volatile_sr_write_enable(&mut self) -> Result<(), Self::Error>;
    async fn write_disable(&mut self) -> Result<(), Self::Error>;
    async fn read_status_register_one(&mut self) -> Result<StatusRegisterOne, Self::Error>;
    async fn write_status_register_one(
        &mut self,
        register: StatusRegisterOne,
    ) -> Result<(), Self::Error>;
    async fn read_status_register_two(&mut self) -> Result<StatusRegisterTwo, Self::Error>;
    async fn write_status_register_two(
        &mut self,
        register: StatusRegisterTwo,
    ) -> Result<(), Self::Error>;
    async fn read_status_register_three(&mut self) -> Result<StatusRegisterThree, Self::Error>;
    async fn write_status_register_three(
        &mut self,
        register: StatusRegisterThree,
    ) -> Result<(), Self::Error>;
    async fn chip_erase(&mut self) -> Result<(), Self::Error>;
    // todo
    // async fn erase_program_suspend(&mut self) -> Result<(), Self::Error>;
    // todo
    // async fn erase_program_resume(&mut self) -> Result<(), Self::Error>;
    async fn power_down(&mut self) -> Result<(), Self::Error>;
    // todo
    // async fn release_power_down(&mut self) -> Result<(), Self::Error>;
    // async fn device_id(&mut self) -> Result<DeviceId, Self::Error>;
    async fn manufacturer_device_id(&mut self) -> Result<DeviceId, Self::Error>;
    // todo
    // async fn jedec_id(&mut self) -> Result<(), Self::Error>;
    // async fn global_block_lock(&mut self) -> Result<(), Self::Error>;
    // async fn global_block_unlock(&mut self) -> Result<(), Self::Error>;
    // async fn enable_reset(&mut self) -> Result<(), Self::Error>;
    // async fn reset_device(&mut self) -> Result<(), Self::Error>;
    // async fn read_unique_id(&mut self) -> Result<(), Self::Error>;
    async fn page_program(&mut self, addr: FlashAddress, data: &[u8]) -> Result<(), Self::Error>;
    async fn sector_erase_4kb(&mut self, addr: FlashAddress) -> Result<(), Self::Error>;
    async fn block_erase_32kb(&mut self, addr: FlashAddress) -> Result<(), Self::Error>;
    async fn block_erase_64kb(&mut self, addr: FlashAddress) -> Result<(), Self::Error>;
    async fn erase_chip(&mut self) -> Result<(), Self::Error>;
    async fn read_data(&mut self, addr: FlashAddress, out: &mut [u8]) -> Result<(), Self::Error>;
    async fn fast_read(&mut self, addr: FlashAddress, out: &mut [u8]) -> Result<(), Self::Error>;
    // todo
    // async fn read_sfdp(&mut self) -> Result<(), Self::Error>;
    // async fn erase_security_register(&mut self) -> Result<(), Self::Error>;
    // async fn program_security_register(&mut self) -> Result<(), Self::Error>;
    // async fn read_security_register(&mut self) -> Result<(), Self::Error>;
    // async fn individual_block_lock(&mut self) -> Result<(), Self::Error>;
    // async fn individual_block_unlock(&mut self) -> Result<(), Self::Error>;
    // async fn read_block_lock(&mut self) -> Result<(), Self::Error>;
}
#[bisync]
impl<SPI: eh::spi::SpiDevice> W25Q128Driver for W25Q128<SPI> {
    type Error = W25Q128Error<SPI::Error>;
    async fn write_enable(&mut self) -> Result<(), Self::Error> {
        self.interface
            .write(&[InstructionCode::WriteEnable as u8])
            .await
            .map_err(W25Q128Error::SpiInduced)
    }
    async fn volatile_sr_write_enable(&mut self) -> Result<(), Self::Error> {
        self.interface
            .write(&[InstructionCode::VolatileSRWriteEnable as u8])
            .await
            .map_err(W25Q128Error::SpiInduced)
    }
    async fn write_disable(&mut self) -> Result<(), Self::Error> {
        self.interface
            .write(&[InstructionCode::WriteDisable as u8])
            .await
            .map_err(W25Q128Error::SpiInduced)
    }
    async fn read_status_register_one(&mut self) -> Result<StatusRegisterOne, Self::Error> {
        let mut sr_bits = [0u8];
        self.interface
            .transaction(&mut [
                Operation::Write(&[InstructionCode::ReadStatusRegisterOne as u8]),
                Operation::Read(&mut [0u8; 8]),
                Operation::Read(&mut sr_bits),
            ])
            .await
            .map_err(W25Q128Error::SpiInduced)?;
        Ok(StatusRegisterOne::from_be_bits(sr_bits[0]))
    }

    async fn read_status_register_two(&mut self) -> Result<StatusRegisterTwo, Self::Error> {
        let mut sr_bits = [0u8];
        self.interface
            .transaction(&mut [
                Operation::Write(&[InstructionCode::ReadStatusRegisterTwo as u8]),
                Operation::Read(&mut [0u8; 8]),
                Operation::Read(&mut sr_bits),
            ])
            .await
            .map_err(W25Q128Error::SpiInduced)?;
        Ok(StatusRegisterTwo::from_be_bits(sr_bits[0]))
    }

    async fn read_status_register_three(&mut self) -> Result<StatusRegisterThree, Self::Error> {
        let mut sr_bits = [0u8];
        self.interface
            .transaction(&mut [
                Operation::Write(&[InstructionCode::ReadStatusRegisterThree as u8]),
                Operation::Read(&mut [0u8; 8]),
                Operation::Read(&mut sr_bits),
            ])
            .await
            .map_err(W25Q128Error::SpiInduced)?;
        Ok(StatusRegisterThree::from_be_bits(sr_bits[0]))
    }
    async fn write_status_register_one(
        &mut self,
        register: StatusRegisterOne,
    ) -> Result<(), Self::Error> {
        self.interface
            .write(&[
                InstructionCode::WriteStatusRegisterOne as u8,
                register.into_bits(),
            ])
            .await
            .map_err(W25Q128Error::SpiInduced)
    }
    async fn write_status_register_two(
        &mut self,
        register: StatusRegisterTwo,
    ) -> Result<(), Self::Error> {
        self.interface
            .write(&[
                InstructionCode::WriteStatusRegisterTwo as u8,
                register.into_bits(),
            ])
            .await
            .map_err(W25Q128Error::SpiInduced)
    }
    async fn write_status_register_three(
        &mut self,
        register: StatusRegisterThree,
    ) -> Result<(), Self::Error> {
        self.interface
            .write(&[
                InstructionCode::WriteStatusRegisterThree as u8,
                register.into_bits(),
            ])
            .await
            .map_err(W25Q128Error::SpiInduced)
    }
    async fn read_data(&mut self, addr: FlashAddress, out: &mut [u8]) -> Result<(), Self::Error> {
        self.interface
            .transaction(&mut [
                Operation::Write(&[
                    InstructionCode::ReadData as u8,
                    addr.0[0],
                    addr.0[1],
                    addr.0[2],
                ]),
                Operation::Read(out),
            ])
            .await
            .map_err(W25Q128Error::SpiInduced)
    }
    async fn fast_read(&mut self, addr: FlashAddress, out: &mut [u8]) -> Result<(), Self::Error> {
        self.interface
            .transaction(&mut [
                Operation::Write(&[
                    InstructionCode::FastRead as u8,
                    addr.0[0],
                    addr.0[1],
                    addr.0[2],
                ]),
                Operation::Write(&[0]), // 1 u8 is 8 dummy clock cycles where nothing is sent
                Operation::Read(out),
            ])
            .await
            .map_err(W25Q128Error::SpiInduced)
    }
    async fn page_program(&mut self, addr: FlashAddress, data: &[u8]) -> Result<(), Self::Error> {
        // TODO: Check data ref size
        self.interface
            .transaction(&mut [
                Operation::Write(&[
                    InstructionCode::PageProgram as u8,
                    addr.0[0],
                    addr.0[1],
                    addr.0[2],
                ]),
                Operation::Write(data),
            ])
            .await
            .map_err(W25Q128Error::SpiInduced)
    }
    async fn sector_erase_4kb(&mut self, addr: FlashAddress) -> Result<(), Self::Error> {
        self.interface
            .write(&[
                InstructionCode::SectorErase4KB as u8,
                addr.0[0],
                addr.0[1],
                addr.0[2],
            ])
            .await
            .map_err(W25Q128Error::SpiInduced)
    }

    async fn block_erase_32kb(&mut self, addr: FlashAddress) -> Result<(), Self::Error> {
        self.interface
            .write(&[
                InstructionCode::BlockErase32KB as u8,
                addr.0[0],
                addr.0[1],
                addr.0[2],
            ])
            .await
            .map_err(W25Q128Error::SpiInduced)
    }

    async fn block_erase_64kb(&mut self, addr: FlashAddress) -> Result<(), Self::Error> {
        self.interface
            .write(&[
                InstructionCode::BlockErase64KB as u8,
                addr.0[0],
                addr.0[1],
                addr.0[2],
            ])
            .await
            .map_err(W25Q128Error::SpiInduced)
    }
    async fn chip_erase(&mut self) -> Result<(), Self::Error> {
        self.interface
            .write(&[InstructionCode::ChipErase as u8])
            .await
            .map_err(W25Q128Error::SpiInduced)
    }
    async fn power_down(&mut self) -> Result<(), Self::Error> {
        self.interface
            .write(&[InstructionCode::PowerDown as u8])
            .await
            .map_err(W25Q128Error::SpiInduced)
    }
    async fn manufacturer_device_id(&mut self) -> Result<DeviceId, Self::Error> {
        let mut manufacturer_id = [0u8];
        let mut device_id = [0u8];
        self.interface
            .transaction(&mut [
                Operation::Write(&[InstructionCode::ManufacturerDeviceID as u8, 0u8, 0u8, 0u8]),
                Operation::Read(&mut manufacturer_id),
                Operation::Read(&mut device_id),
            ])
            .await
            .map_err(W25Q128Error::SpiInduced)?;
        Ok(DeviceId(device_id[0]))
    }
    async fn erase_chip(&mut self) -> Result<(), Self::Error> {
        self.interface
            .transaction(&mut [Operation::Write(&[InstructionCode::ChipErase as u8])])
            .await
            .map_err(W25Q128Error::SpiInduced)
    }
}

#[bisync]
#[allow(async_fn_in_trait)]
pub trait W25Q128WrapperDriver {
    type Inner: W25Q128Driver;
    fn inner(&mut self) -> &mut Self::Inner;
    async fn wait_until_ready(&mut self) -> Result<(), <Self::Inner as W25Q128Driver>::Error> {
        loop {
            match self.inner().read_status_register_one().await {
                Ok(status) if !status.busy() => return Ok(()),
                _ => continue,
            }
        }
    }
    async fn enable_write(&mut self) -> Result<(), <Self::Inner as W25Q128Driver>::Error>;
    async fn read_bytes(
        &mut self,
        addr: FlashAddress,
        out: &mut [u8],
    ) -> Result<(), <Self::Inner as W25Q128Driver>::Error> {
        self.inner().read_data(addr, out).await
    }
    async fn read_bytes_fast(
        &mut self,
        addr: FlashAddress,
        out: &mut [u8],
    ) -> Result<(), <Self::Inner as W25Q128Driver>::Error> {
        self.inner().fast_read(addr, out).await
    }
    async fn write_page(
        &mut self,
        addr: FlashAddress,
        page_data: &[u8; 256],
    ) -> Result<(), <Self::Inner as W25Q128Driver>::Error> {
        assert!(addr.is_page_aligned());
        self.enable_write().await?;
        self.inner().page_program(addr, page_data).await?;
        self.wait_until_ready().await
    }
    async fn erase_chip(&mut self) -> Result<(), <Self::Inner as W25Q128Driver>::Error> {
        self.enable_write().await?;
        self.inner().erase_chip().await?;
        self.wait_until_ready().await
    }
}

#[bisync]
impl<SPI: eh::spi::SpiDevice> W25Q128WrapperDriver for W25Q128Wrapper<SPI> {
    type Inner = W25Q128<SPI>;
    fn inner(&mut self) -> &mut Self::Inner {
        &mut self.interface
    }
    async fn enable_write(&mut self) -> Result<(), <Self::Inner as W25Q128Driver>::Error> {
        let inner = self.inner();
        inner.write_enable().await?;
        let status = inner.read_status_register_one().await?;
        if status.wel() {
            Ok(())
        } else {
            Err(W25Q128Error::WriteEnableFailed)
        }
    }
}
