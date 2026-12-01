use crate::core::bits::Bits;
use crate::core::instruction::{Instruction, Reg2RdRmParams};

use super::{decode_UDF_t2, is_bad_reg};

#[allow(non_snake_case)]
pub fn decode_RBIT_t1(opcode: u32) -> Instruction {
    let params = Reg2RdRmParams {
        rd: opcode.get_bits(8..12).into(),
        rm: opcode.get_bits(0..4).into(),
    };
    if opcode.get_bits(16..20) != opcode.get_bits(0..4)
        || is_bad_reg(params.rd)
        || is_bad_reg(params.rm)
    {
        return decode_UDF_t2(opcode);
    }
    Instruction::RBIT { params }
}
