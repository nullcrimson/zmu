use crate::core::instruction::Instruction;

use super::decode_reg3_dsp;

#[allow(non_snake_case)]
pub fn decode_QADD16_t1(opcode: u32) -> Instruction {
    decode_reg3_dsp(opcode, |params| Instruction::QADD16 { params })
}

#[allow(non_snake_case)]
pub fn decode_QSUB16_t1(opcode: u32) -> Instruction {
    decode_reg3_dsp(opcode, |params| Instruction::QSUB16 { params })
}

#[allow(non_snake_case)]
pub fn decode_UQADD8_t1(opcode: u32) -> Instruction {
    decode_reg3_dsp(opcode, |params| Instruction::UQADD8 { params })
}

#[allow(non_snake_case)]
pub fn decode_UQADD16_t1(opcode: u32) -> Instruction {
    decode_reg3_dsp(opcode, |params| Instruction::UQADD16 { params })
}

#[allow(non_snake_case)]
pub fn decode_UQSUB8_t1(opcode: u32) -> Instruction {
    decode_reg3_dsp(opcode, |params| Instruction::UQSUB8 { params })
}

#[allow(non_snake_case)]
pub fn decode_UQSUB16_t1(opcode: u32) -> Instruction {
    decode_reg3_dsp(opcode, |params| Instruction::UQSUB16 { params })
}
