#[cfg(feature = "has-dsp-ext")]
use crate::Processor;

#[cfg(feature = "has-dsp-ext")]
use crate::executor::{ExecuteSuccess, ExecutorHelper};

#[cfg(feature = "has-dsp-ext")]
use super::ExecuteResult;
#[cfg(feature = "has-dsp-ext")]
use crate::core::instruction::Reg3NoSetFlagsParams;
#[cfg(feature = "has-dsp-ext")]
use crate::core::{
    bits::Bits,
    register::{Apsr, BaseReg},
};

/// Parallel add/subtract operations (DSP extension)
#[cfg(feature = "has-dsp-ext")]
pub trait IsaParallelAddSub {
    fn exec_uadd8(&mut self, params: &Reg3NoSetFlagsParams) -> ExecuteResult;
    fn exec_qadd16(&mut self, params: &Reg3NoSetFlagsParams) -> ExecuteResult;
    fn exec_qsub16(&mut self, params: &Reg3NoSetFlagsParams) -> ExecuteResult;
    fn exec_uqadd8(&mut self, params: &Reg3NoSetFlagsParams) -> ExecuteResult;
    fn exec_uqadd16(&mut self, params: &Reg3NoSetFlagsParams) -> ExecuteResult;
    fn exec_uqsub8(&mut self, params: &Reg3NoSetFlagsParams) -> ExecuteResult;
    fn exec_uqsub16(&mut self, params: &Reg3NoSetFlagsParams) -> ExecuteResult;
}

#[cfg(feature = "has-dsp-ext")]
type LaneOp = fn(u32, u32) -> u32;

#[cfg(feature = "has-dsp-ext")]
fn lanes(rn: u32, rm: u32, width: usize, op: LaneOp) -> u32 {
    let mut result: u32 = 0;
    for start in (0..32).step_by(width) {
        let bits = start..start + width;
        result.set_bits(
            bits.clone(),
            op(rn.get_bits(bits.clone()), rm.get_bits(bits)),
        );
    }
    result
}

#[cfg(feature = "has-dsp-ext")]
fn signed_sat16(value: i32) -> u32 {
    u32::from(value.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as u16)
}

#[cfg(feature = "has-dsp-ext")]
fn halfword_as_i32(halfword: u32) -> i32 {
    i32::from(halfword as u16 as i16)
}

#[cfg(feature = "has-dsp-ext")]
fn exec_lanes(
    core: &mut Processor,
    params: &Reg3NoSetFlagsParams,
    width: usize,
    op: LaneOp,
) -> ExecuteSuccess {
    if core.condition_passed() {
        let result = lanes(core.get_r(params.rn), core.get_r(params.rm), width, op);
        core.set_r(params.rd, result);
        return ExecuteSuccess::Taken { cycles: 1 };
    }
    ExecuteSuccess::NotTaken
}

#[cfg(feature = "has-dsp-ext")]
impl IsaParallelAddSub for Processor {
    fn exec_uadd8(&mut self, params: &Reg3NoSetFlagsParams) -> ExecuteResult {
        if self.condition_passed() {
            let rm: u32 = self.get_r(params.rm);
            let rn: u32 = self.get_r(params.rn);

            let sum1: u32 = rn.get_bits(0..8) + rm.get_bits(0..8);
            let sum2: u32 = rn.get_bits(8..16) + rm.get_bits(8..16);
            let sum3: u32 = rn.get_bits(16..24) + rm.get_bits(16..24);
            let sum4: u32 = rn.get_bits(24..32) + rm.get_bits(24..32);

            let mut result: u32 = sum1.get_bits(0..8);
            result.set_bits(8..16, sum2.get_bits(0..8));
            result.set_bits(16..24, sum3.get_bits(0..8));
            result.set_bits(24..32, sum4.get_bits(0..8));
            self.set_r(params.rd, result);

            self.psr.set_ge0(sum1 >= 0x100);
            self.psr.set_ge1(sum2 >= 0x100);
            self.psr.set_ge2(sum3 >= 0x100);
            self.psr.set_ge3(sum4 >= 0x100);

            return Ok(ExecuteSuccess::Taken { cycles: 1 });
        }
        Ok(ExecuteSuccess::NotTaken)
    }

    fn exec_qadd16(&mut self, params: &Reg3NoSetFlagsParams) -> ExecuteResult {
        Ok(exec_lanes(self, params, 16, |n, m| {
            signed_sat16(halfword_as_i32(n) + halfword_as_i32(m))
        }))
    }

    fn exec_qsub16(&mut self, params: &Reg3NoSetFlagsParams) -> ExecuteResult {
        Ok(exec_lanes(self, params, 16, |n, m| {
            signed_sat16(halfword_as_i32(n) - halfword_as_i32(m))
        }))
    }

    fn exec_uqadd8(&mut self, params: &Reg3NoSetFlagsParams) -> ExecuteResult {
        Ok(exec_lanes(self, params, 8, |n, m| (n + m).min(0xff)))
    }

    fn exec_uqadd16(&mut self, params: &Reg3NoSetFlagsParams) -> ExecuteResult {
        Ok(exec_lanes(self, params, 16, |n, m| (n + m).min(0xffff)))
    }

    fn exec_uqsub8(&mut self, params: &Reg3NoSetFlagsParams) -> ExecuteResult {
        Ok(exec_lanes(self, params, 8, u32::saturating_sub))
    }

    fn exec_uqsub16(&mut self, params: &Reg3NoSetFlagsParams) -> ExecuteResult {
        Ok(exec_lanes(self, params, 16, u32::saturating_sub))
    }
}

#[cfg(all(test, not(feature = "has-dsp-ext")))]
mod tests {
    use crate::Processor;
    use crate::core::{instruction::Instruction, register::Reg};
    use crate::executor::ExecutorHelper;

    #[cfg(not(feature = "has-dsp-ext"))]
    #[test]
    fn test_uadd8_without_dsp_is_undef() {
        use crate::core::fault::Fault;
        use crate::core::instruction::Reg3NoSetFlagsParams;
        let mut core = Processor::new();
        let instruction = Instruction::UADD8 {
            params: Reg3NoSetFlagsParams {
                rd: Reg::R0,
                rn: Reg::R1,
                rm: Reg::R2,
            },
        };
        let result = core.execute_internal(&instruction);
        assert_eq!(result, Err(Fault::UndefInstr));
    }
}

#[cfg(all(test, feature = "has-dsp-ext"))]
mod dsp_tests {
    use crate::Processor;
    use crate::core::{
        instruction::{Instruction, Reg3NoSetFlagsParams},
        register::{BaseReg, Reg},
    };
    use crate::executor::ExecutorHelper;

    #[test]
    fn test_qadd16_saturates_both_lanes() {
        let mut core = Processor::new();
        core.psr.value = 0;
        core.set_r(Reg::R1, 0x7000_9000);
        core.set_r(Reg::R2, 0x2000_e000);

        let instruction = Instruction::QADD16 {
            params: Reg3NoSetFlagsParams {
                rd: Reg::R0,
                rn: Reg::R1,
                rm: Reg::R2,
            },
        };
        core.execute_internal(&instruction).unwrap();

        assert_eq!(core.get_r(Reg::R0), 0x7fff_8000);
        assert_eq!(core.psr.value, 0);
    }

    #[test]
    fn test_qsub16_saturates_high_lane() {
        let mut core = Processor::new();
        core.psr.value = 0;
        core.set_r(Reg::R1, 0x8000_0005);
        core.set_r(Reg::R2, 0x0001_0003);

        let instruction = Instruction::QSUB16 {
            params: Reg3NoSetFlagsParams {
                rd: Reg::R0,
                rn: Reg::R1,
                rm: Reg::R2,
            },
        };
        core.execute_internal(&instruction).unwrap();

        assert_eq!(core.get_r(Reg::R0), 0x8000_0002);
        assert_eq!(core.psr.value, 0);
    }

    #[test]
    fn test_uqadd8_saturates_per_byte() {
        let mut core = Processor::new();
        core.psr.value = 0;
        core.set_r(Reg::R1, 0x80ff_1001);
        core.set_r(Reg::R2, 0x9001_2002);

        let instruction = Instruction::UQADD8 {
            params: Reg3NoSetFlagsParams {
                rd: Reg::R0,
                rn: Reg::R1,
                rm: Reg::R2,
            },
        };
        core.execute_internal(&instruction).unwrap();

        assert_eq!(core.get_r(Reg::R0), 0xffff_3003);
        assert_eq!(core.psr.value, 0);
    }

    #[test]
    fn test_uqadd16_saturates_high_lane() {
        let mut core = Processor::new();
        core.psr.value = 0;
        core.set_r(Reg::R1, 0xffff_1234);
        core.set_r(Reg::R2, 0x0001_0001);

        let instruction = Instruction::UQADD16 {
            params: Reg3NoSetFlagsParams {
                rd: Reg::R0,
                rn: Reg::R1,
                rm: Reg::R2,
            },
        };
        core.execute_internal(&instruction).unwrap();

        assert_eq!(core.get_r(Reg::R0), 0xffff_1235);
        assert_eq!(core.psr.value, 0);
    }

    #[test]
    fn test_uqsub8_clamps_to_zero() {
        let mut core = Processor::new();
        core.psr.value = 0;
        core.set_r(Reg::R1, 0x1020_3040);
        core.set_r(Reg::R2, 0x2010_3050);

        let instruction = Instruction::UQSUB8 {
            params: Reg3NoSetFlagsParams {
                rd: Reg::R0,
                rn: Reg::R1,
                rm: Reg::R2,
            },
        };
        core.execute_internal(&instruction).unwrap();

        assert_eq!(core.get_r(Reg::R0), 0x0010_0000);
        assert_eq!(core.psr.value, 0);
    }

    #[test]
    fn test_uqsub16_clamps_to_zero() {
        let mut core = Processor::new();
        core.psr.value = 0;
        core.set_r(Reg::R1, 0x0005_8000);
        core.set_r(Reg::R2, 0x0006_0001);

        let instruction = Instruction::UQSUB16 {
            params: Reg3NoSetFlagsParams {
                rd: Reg::R0,
                rn: Reg::R1,
                rm: Reg::R2,
            },
        };
        core.execute_internal(&instruction).unwrap();

        assert_eq!(core.get_r(Reg::R0), 0x0000_7fff);
        assert_eq!(core.psr.value, 0);
    }
}
