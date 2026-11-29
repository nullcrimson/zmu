use crate::core::bits::Bits;
use crate::core::instruction::{Instruction, Reg3ShiftNoSetFlagsParams};
use crate::core::operation::decode_imm_shift;

use super::{decode_UDF_t2, is_bad_reg};

#[allow(non_snake_case)]
pub fn decode_PKH_t1(opcode: u32) -> Instruction {
    let tbform = opcode.get_bit(5);
    let imm5 = ((opcode.get_bits(12..15) << 2) | opcode.get_bits(6..8)) as u8;
    let (shift_t, shift_n) = decode_imm_shift(u8::from(tbform) << 1, imm5);
    let params = Reg3ShiftNoSetFlagsParams {
        rd: opcode.get_bits(8..12).into(),
        rn: opcode.get_bits(16..20).into(),
        rm: opcode.get_bits(0..4).into(),
        shift_t,
        shift_n,
    };
    if is_bad_reg(params.rd) || is_bad_reg(params.rn) || is_bad_reg(params.rm) {
        return decode_UDF_t2(opcode);
    }
    if tbform {
        Instruction::PKHTB { params }
    } else {
        Instruction::PKHBT { params }
    }
}
