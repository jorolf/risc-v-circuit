use std::{
    fs::File,
    io::{self, BufWriter, Write},
};

use bitflags::bitflags;

bitflags! {
    #[derive(Debug, Clone, Copy)]
    struct MicroInstruction: u32 {
        const REG_READ      = 0b00000000_00000000_00000001;
        const REG_WRITE     = 0b00000000_00000000_00000010;
        const REG_SEL_SRC2  = 0b00000000_00000000_00001100;
        const REG_SEL_SRC1  = 0b00000000_00000000_00001000;
        const REG_SEL_DEST  = 0b00000000_00000000_00000100;
        const REG_SEL_ZERO  = 0b00000000_00000000_00000000;

        const IMM_TYPE_U    = 0b00000000_00000000_01110000;
        const IMM_TYPE_S    = 0b00000000_00000000_00110000;
        const IMM_TYPE_I    = 0b00000000_00000000_00100000;
        const IMM_TYPE_B    = 0b00000000_00000000_00010000;
        const IMM_TYPE_J    = 0b00000000_00000000_01000000;

        const MEM_ADDR      = 0b00000000_00000000_10000000;
        const MEM_STORE_W   = 0b00000010_00000001_00000000;
        const MEM_STORE_H   = 0b00000001_00000001_00000000;
        const MEM_STORE_B   = 0b00000000_00000001_00000000;
        const MEM_LOAD_UW   = 0b00000110_00000010_00000000;
        const MEM_LOAD_UH   = 0b00000101_00000010_00000000;
        const MEM_LOAD_UB   = 0b00000100_00000010_00000000;
        const MEM_LOAD_W    = 0b00000010_00000010_00000000;
        const MEM_LOAD_H    = 0b00000001_00000010_00000000;
        const MEM_LOAD_B    = 0b00000000_00000010_00000000;

        const ALU_SET_1     = 0b00000000_00000100_00000000;
        const ALU_SET_2     = 0b00000000_00001000_00000000;
        const ALU_ENABLE    = 0b00000000_00010000_00000000;

        const ALU_FUNC_AND  = 0b00000111_00010000_00000000;
        const ALU_FUNC_OR   = 0b00000110_00010000_00000000;
        const ALU_FUNC_SRA  = 0b00001101_00010000_00000000;
        const ALU_FUNC_SRL  = 0b00000101_00010000_00000000;
        const ALU_FUNC_XOR  = 0b00000100_00010000_00000000;
        const ALU_FUNC_EQ   = 0b00000011_00010000_00000000;
        const ALU_FUNC_SLTU = 0b00001010_00010000_00000000;
        const ALU_FUNC_SLT  = 0b00000010_00010000_00000000;
        const ALU_FUNC_SLL  = 0b00000001_00010000_00000000;
        const ALU_FUNC_SUB  = 0b00001000_00010000_00000000;
        const ALU_FUNC_ADD  = 0b00000000_00010000_00000000;

        const PC_INC        = 0b00000000_00100000_00000000;
        const PC_WRITE      = 0b00000000_01000000_00000000;
        const PC_READ       = 0b00000000_10000000_00000000;
        const PC_FLAG_WRITE = 0b00010000_00000000_00000000;
        const PC_FLAG_INV   = 0b00100000_00000000_00000000;

        const INST_WRITE    = 0b01000000_00000000_00000000;

        const HALT          = 0b10000000_00000000_00000000;
    }
}

const INST_OP_BITS: usize = 5;
const INST_OP_MASK: usize = (1 << INST_OP_BITS) - 1;
const INST_OP_SHIFT: usize = INST_FUNC_BITS + INST_FUNC_SHIFT;

const INST_FUNC_BITS: usize = 3;
const INST_FUNC_MASK: usize = (1 << INST_FUNC_BITS) - 1;
const INST_FUNC_SHIFT: usize = INST_ALT_FUNC_BITS + INST_ALT_FUNC_SHIFT;

const INST_ALT_FUNC_BITS: usize = 1;
const INST_ALT_FUNC_MASK: usize = (1 << INST_ALT_FUNC_BITS) - 1;
const INST_ALT_FUNC_SHIFT: usize = INST_STEP_BITS + INST_STEP_SHIFT;

const INST_STEP_BITS: usize = 3;
const INST_STEP_MASK: usize = (1 << INST_STEP_BITS) - 1;
const INST_STEP_SHIFT: usize = 0;

const INST_BITS: usize = INST_OP_BITS + INST_FUNC_BITS + INST_ALT_FUNC_BITS + INST_STEP_BITS;

fn get_uinstructions(
    _opcode: usize,
    _func: usize,
    _alt_func: usize,
    _step: usize,
) -> MicroInstruction {
    MicroInstruction::HALT
}

fn main() -> io::Result<()> {
    let uinstructions: [_; 1 << INST_BITS] = std::array::from_fn(|idx| {
        let opcode = (idx >> INST_OP_SHIFT) & INST_OP_MASK;
        let func = (idx >> INST_FUNC_SHIFT) & INST_FUNC_MASK;
        let alt_func = (idx >> INST_ALT_FUNC_SHIFT) & INST_ALT_FUNC_MASK;
        let step = (idx >> INST_STEP_SHIFT) & INST_STEP_MASK;
        get_uinstructions(opcode, func, alt_func, step)
    });

    let mut hex_file = BufWriter::new(File::create("generated/microcode.hex")?);
    writeln!(&mut hex_file, "v3.0 hex words plain")?;

    for (idx, uinst) in uinstructions.iter().enumerate() {
        write!(&mut hex_file, "{:06X}", uinst.bits())?;
        if idx % 8 == 7 {
            writeln!(&mut hex_file)?;
        } else {
            write!(&mut hex_file, " ")?;
        }
    }

    Ok(())
}
