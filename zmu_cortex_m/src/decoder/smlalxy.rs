use crate::core::bits::Bits;
use crate::core::instruction::{Instruction, Reg643232HighParams};

use super::{decode_UDF_t2, is_bad_reg};

#[allow(non_snake_case)]
pub fn decode_SMLALXY_t1(opcode: u32) -> Instruction {
    let params = Reg643232HighParams {
        rdlo: opcode.get_bits(12..16).into(),
        rdhi: opcode.get_bits(8..12).into(),
        rn: opcode.get_bits(16..20).into(),
        rm: opcode.get_bits(0..4).into(),
        n_high: opcode.get_bit(5),
        m_high: opcode.get_bit(4),
    };
    if is_bad_reg(params.rdlo)
        || is_bad_reg(params.rdhi)
        || is_bad_reg(params.rn)
        || is_bad_reg(params.rm)
        || params.rdhi == params.rdlo
    {
        return decode_UDF_t2(opcode);
    }
    Instruction::SMLALXY { params }
}
