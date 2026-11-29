use crate::core::instruction::Instruction;

use super::decode_reg3_dsp;

#[allow(non_snake_case)]
pub fn decode_QADD_t1(opcode: u32) -> Instruction {
    decode_reg3_dsp(opcode, |params| Instruction::QADD { params })
}

#[allow(non_snake_case)]
pub fn decode_QSUB_t1(opcode: u32) -> Instruction {
    decode_reg3_dsp(opcode, |params| Instruction::QSUB { params })
}
