use crate::core::bits::Bits;
use crate::core::instruction::{Instruction, Reg2UsizeParams};

use super::{decode_UDF_t2, is_bad_reg};

#[allow(non_snake_case)]
pub fn decode_UXTB16_t1(opcode: u32) -> Instruction {
    let params = Reg2UsizeParams {
        rd: opcode.get_bits(8..12).into(),
        rm: opcode.get_bits(0..4).into(),
        rotation: (opcode.get_bits(4..6) << 3) as usize,
    };
    if is_bad_reg(params.rd) || is_bad_reg(params.rm) {
        return decode_UDF_t2(opcode);
    }
    Instruction::UXTB16 { params }
}
