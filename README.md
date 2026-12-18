# LearNES
### A NES emulator to learn how NES emulators work :P
#### The reference guide will be [Chris Siebert](https://github.com/100thCoin) NES emulation tutorial.

#### 1 - Power On
- Implemented RAM and ROM array spaces
- Loaded a NES ROM into the ROM array
- Loaded the PC with the *Reset Vector* value

#### 2 - Running 1_Example.nes
- Implemented LDA, LDX and LDY instructions

#### 3 - void Write(ushort Address, byte Value)
- Implemented Write memory function
- Implemented STA Zero Page and Absolute

#### 4 - Running 2_ReadWrite.nes
- Implemented LDA Zero Page and Absolute
- Implemente LDX, LDX, both Zero Page and Absolute
- Implemented STX and STY, both Zero Page and Absolute

#### 5 - The Status Flags
- Implemented status flags zero and negative set during Load instructions

#### 6 - Branches
- Implemented Branches instructions
- Small refactor in opcodes handling, similar operation are now dealt together

#### 7 - Running 3_Branches.nes
- 3_Branches.nes runs correctly

#### 8 - The Stack
