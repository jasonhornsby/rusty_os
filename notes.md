# How does the BIOS work

- The bios inits all the hardware
- As its last step it loads 512 bytes to memory address 0x7c00
- It only does this if the sector is considered valid
  - The section is considered valid if has the `BIOS Boot Signature`
  - the Signature is 0x55 followed by 0xAA in offset bytes 510 and 511
