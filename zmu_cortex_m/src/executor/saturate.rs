use crate::Processor;

use crate::executor::{ExecuteSuccess, ExecutorHelper};

use super::ExecuteResult;
#[cfg(feature = "has-dsp-ext")]
use crate::core::instruction::Reg2Sat16Params;
use crate::core::instruction::Reg2SatParams;
use crate::core::operation::shift;
use crate::core::register::{Apsr, BaseReg};

/// Saturate operations
pub trait IsaSaturate {
    fn exec_usat(&mut self, params: &Reg2SatParams) -> ExecuteResult;
    #[cfg(feature = "has-dsp-ext")]
    fn exec_usat16(&mut self, params: &Reg2Sat16Params) -> ExecuteResult;
}

fn unsigned_sat_q(value: i64, saturate_to: u8) -> (u32, bool) {
    let saturated = value.clamp(0, (1_i64 << saturate_to) - 1);
    (saturated as u32, saturated != value)
}

impl IsaSaturate for Processor {
    fn exec_usat(&mut self, params: &Reg2SatParams) -> ExecuteResult {
        if self.condition_passed() {
            let operand = shift(
                self.get_r(params.rn),
                params.shift_t,
                params.shift_n as usize,
                self.psr.get_c(),
            );
            let (result, saturated) = unsigned_sat_q(i64::from(operand as i32), params.saturate_to);
            self.set_r(params.rd, result);
            if saturated {
                self.psr.set_q(true);
            }
            return Ok(ExecuteSuccess::Taken { cycles: 1 });
        }
        Ok(ExecuteSuccess::NotTaken)
    }

    #[cfg(feature = "has-dsp-ext")]
    fn exec_usat16(&mut self, params: &Reg2Sat16Params) -> ExecuteResult {
        if self.condition_passed() {
            let rn = self.get_r(params.rn);
            let (low, low_saturated) =
                unsigned_sat_q(i64::from(rn as u16 as i16), params.saturate_to);
            let (high, high_saturated) =
                unsigned_sat_q(i64::from((rn >> 16) as u16 as i16), params.saturate_to);
            self.set_r(params.rd, (high << 16) | low);
            if low_saturated || high_saturated {
                self.psr.set_q(true);
            }
            return Ok(ExecuteSuccess::Taken { cycles: 1 });
        }
        Ok(ExecuteSuccess::NotTaken)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{
        instruction::{Instruction, SRType},
        register::Reg,
    };

    #[test]
    fn test_usat_lsl_saturates_high_and_sets_q() {
        let mut core = Processor::new();
        core.psr.value = 0;
        core.set_r(Reg::R1, 0x0001_2345);

        let instruction = Instruction::USAT {
            params: Reg2SatParams {
                rd: Reg::R0,
                rn: Reg::R1,
                saturate_to: 16,
                shift_t: SRType::LSL,
                shift_n: 4,
            },
        };
        core.execute_internal(&instruction).unwrap();

        assert_eq!(core.get_r(Reg::R0), 0x0000_ffff);
        assert!(core.psr.get_q());
    }

    #[test]
    fn test_usat_asr_negative_clamps_to_zero() {
        let mut core = Processor::new();
        core.psr.value = 0;
        core.set_r(Reg::R1, 0xffff_ff00);

        let instruction = Instruction::USAT {
            params: Reg2SatParams {
                rd: Reg::R0,
                rn: Reg::R1,
                saturate_to: 8,
                shift_t: SRType::ASR,
                shift_n: 3,
            },
        };
        core.execute_internal(&instruction).unwrap();

        assert_eq!(core.get_r(Reg::R0), 0x0000_0000);
        assert!(core.psr.get_q());
    }

    #[test]
    fn test_usat_in_range_leaves_q_clear() {
        let mut core = Processor::new();
        core.psr.value = 0;
        core.set_r(Reg::R1, 0x0000_00c8);

        let instruction = Instruction::USAT {
            params: Reg2SatParams {
                rd: Reg::R0,
                rn: Reg::R1,
                saturate_to: 8,
                shift_t: SRType::LSL,
                shift_n: 0,
            },
        };
        core.execute_internal(&instruction).unwrap();

        assert_eq!(core.get_r(Reg::R0), 0x0000_00c8);
        assert!(!core.psr.get_q());
    }

    #[cfg(feature = "has-dsp-ext")]
    #[test]
    fn test_usat16_saturates_each_halfword() {
        let mut core = Processor::new();
        core.psr.value = 0;
        core.set_r(Reg::R1, 0xff80_0400);

        let instruction = Instruction::USAT16 {
            params: Reg2Sat16Params {
                rd: Reg::R0,
                rn: Reg::R1,
                saturate_to: 10,
            },
        };
        core.execute_internal(&instruction).unwrap();

        assert_eq!(core.get_r(Reg::R0), 0x0000_03ff);
        assert!(core.psr.get_q());
    }
}
