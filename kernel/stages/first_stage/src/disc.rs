#[repr(C, packed)]
pub struct DiscAddressPacket {
    packet_size: u8,
    zero: u8,
    num_of_sectors: u16,
    memory_address: u16,
    segment: u16,
    /// The LBA address of the first sector
    abs_block_num: u64,
}

impl DiscAddressPacket {
    pub fn new(num_of_sectors: u16, memory_address: u16, segment: u16, abs_block_num: u16) -> Self {
        Self {
            packet_size: size_of::<Self>() as u8,
            zero: 0,
            // Number of sectors to read, this can be a max of 128 sectors.
            // This is because the address increments every time we read a
            // sector. The largest number a register in this
            // mode can hold is 2^16 When divided by a sector
            // size, we get that we can read only 128 sectors.
            num_of_sectors: num_of_sectors.min(128),
            // The initial memory address
            memory_address,
            // The segment the memory address is in
            segment,
            // The starting LBA address to read from
            abs_block_num,
        }
    }

    pub fn load(&self, disc_number: u8) {
        unsafe {
            asm!(
                // si register is required for llvm it's content needs to be
                // saved
                "push si",
                // Set the packet address in `si` and format it for a 16bit
                // register
                "mov si, {0:x}",
                // Put function code in `ah`
                "mov ah, {1}",
                // Put disk number in `dl`
                "mov dl, {2}",
                // Call the `disk interrupt`
                "int {3}",
                // Restore si for llvm internal use.
                "pop si",
                in(reg) self as *const Self as u16,
                const DiskInterrupt::ExtendedRead as u8,
                in(reg_byte) disk_number,
                const BiosInterrupts::Disk as u8,
            )
        }
    }
}
