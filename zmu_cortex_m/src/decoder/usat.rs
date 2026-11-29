use crate::core::bits::Bits;
#[cfg(feature = "has-dsp-ext")]
use crate::core::instruction::Reg2Sat16Params;
use crate::core::instruction::{Instruction, Reg2SatParams};
use crate::core::operation::decode_imm_shift;

use super::{decode_UDF_t2, is_bad_reg};

#[allow(non_snake_case)]
pub fn decode_USAT_t1(opcode: u32) -> Instruction {
    let sh = opcode.get_bit(21);
    let imm5 = ((opcode.get_bits(12..15) << 2) | opcode.get_bits(6..8)) as u8;
    if sh && imm5 == 0 {
        return decode_UDF_t2(opcode);
    }
    let (shift_t, shift_n) = decode_imm_shift(u8::from(sh) << 1, imm5);
    let params = Reg2SatParams {
        rd: opcode.get_bits(8..12).into(),
        rn: opcode.get_bits(16..20).into(),
        saturate_to: opcode.get_bits(0..5) as u8,
        shift_t,
        shift_n,
    };
    if is_bad_reg(params.rd) || is_bad_reg(params.rn) {
        return decode_UDF_t2(opcode);
    }
    Instruction::USAT { params }
}

#[cfg(feature = "has-dsp-ext")]
#[allow(non_snake_case)]
pub fn decode_USAT16_t1(opcode: u32) -> Instruction {
    let params = Reg2Sat16Params {
        rd: opcode.get_bits(8..12).into(),
        rn: opcode.get_bits(16..20).into(),
        saturate_to: opcode.get_bits(0..4) as u8,
    };
    if is_bad_reg(params.rd) || is_bad_reg(params.rn) {
        return decode_UDF_t2(opcode);
    }
    Instruction::USAT16 { params }
}
