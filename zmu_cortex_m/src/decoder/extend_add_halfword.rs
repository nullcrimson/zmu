use crate::core::bits::Bits;
use crate::core::instruction::{Instruction, Reg3UsizeParams};
use crate::core::register::Reg;

use super::{decode_UDF_t2, is_bad_reg};

fn decode_extend_add(opcode: u32, variant: fn(Reg3UsizeParams) -> Instruction) -> Instruction {
    let params = Reg3UsizeParams {
        rd: opcode.get_bits(8..12).into(),
        rn: opcode.get_bits(16..20).into(),
        rm: opcode.get_bits(0..4).into(),
        rotation: (opcode.get_bits(4..6) << 3) as usize,
    };
    if is_bad_reg(params.rd) || params.rn == Reg::SP || is_bad_reg(params.rm) {
        return decode_UDF_t2(opcode);
    }
    variant(params)
}

#[allow(non_snake_case)]
pub fn decode_SXTAH_t1(opcode: u32) -> Instruction {
    decode_extend_add(opcode, |params| Instruction::SXTAH { params })
}

#[allow(non_snake_case)]
pub fn decode_UXTAH_t1(opcode: u32) -> Instruction {
    decode_extend_add(opcode, |params| Instruction::UXTAH { params })
}
