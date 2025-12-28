#![no_std]
#![no_main]

mod disc;

use disc::DiscAddressPacket;

pub const DISK_NUMBER_OFFSET: u16 = 0x7BFE;

#[unsafe(no_mangle)]
fn first_stage() {
    let disc_number = unsafe { core::ptr::read(DISK_NUMBER_OFFSET as *const u8) };

    let dap = DiscAddressPacket::new(4, 0, 0x7e0, 1);
    dap.load(disc_number)
}

#[panic_handler]
pub fn panic_handler(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
