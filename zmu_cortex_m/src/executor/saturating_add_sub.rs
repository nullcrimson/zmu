#[cfg(feature = "has-dsp-ext")]
use crate::Processor;

#[cfg(feature = "has-dsp-ext")]
use crate::executor::{ExecuteSuccess, ExecutorHelper};

#[cfg(feature = "has-dsp-ext")]
use super::ExecuteResult;
#[cfg(feature = "has-dsp-ext")]
use crate::core::instruction::Reg3NoSetFlagsParams;
#[cfg(feature = "has-dsp-ext")]
use crate::core::register::{Apsr, BaseReg};

/// Saturating add/subtract operations (DSP extension)
#[cfg(feature = "has-dsp-ext")]
pub trait IsaSaturatingAddSub {
    fn exec_qadd(&mut self, params: &Reg3NoSetFlagsParams) -> ExecuteResult;
    fn exec_qsub(&mut self, params: &Reg3NoSetFlagsParams) -> ExecuteResult;
}

#[cfg(feature = "has-dsp-ext")]
fn signed_sat_q32(value: i64) -> (u32, bool) {
    let saturated = value.clamp(i64::from(i32::MIN), i64::from(i32::MAX));
    (saturated as i32 as u32, saturated != value)
}

#[cfg(feature = "has-dsp-ext")]
fn exec_saturating(
    core: &mut Processor,
    params: &Reg3NoSetFlagsParams,
    op: fn(i64, i64) -> i64,
) -> ExecuteSuccess {
    if core.condition_passed() {
        let rm = i64::from(core.get_r(params.rm) as i32);
        let rn = i64::from(core.get_r(params.rn) as i32);
        let (result, saturated) = signed_sat_q32(op(rm, rn));
        core.set_r(params.rd, result);
        if saturated {
            core.psr.set_q(true);
        }
        return ExecuteSuccess::Taken { cycles: 1 };
    }
    ExecuteSuccess::NotTaken
}

#[cfg(feature = "has-dsp-ext")]
impl IsaSaturatingAddSub for Processor {
    fn exec_qadd(&mut self, params: &Reg3NoSetFlagsParams) -> ExecuteResult {
        Ok(exec_saturating(self, params, |m, n| m + n))
    }

    fn exec_qsub(&mut self, params: &Reg3NoSetFlagsParams) -> ExecuteResult {
        Ok(exec_saturating(self, params, |m, n| m - n))
    }
}

#[cfg(all(test, feature = "has-dsp-ext"))]
mod tests {
    use crate::Processor;
    use crate::core::{
        instruction::{Instruction, Reg3NoSetFlagsParams},
        register::{Apsr, BaseReg, Reg},
    };
    use crate::executor::ExecutorHelper;

    #[test]
    fn test_qadd_saturates_and_sets_q() {
        let mut core = Processor::new();
        core.psr.value = 0;
        core.psr.set_q(false);
        core.set_r(Reg::R1, 0x7fff_fff0);
        core.set_r(Reg::R2, 0x0000_0020);

        let instruction = Instruction::QADD {
            params: Reg3NoSetFlagsParams {
                rd: Reg::R0,
                rm: Reg::R1,
                rn: Reg::R2,
            },
        };
        core.execute_internal(&instruction).unwrap();

        assert_eq!(core.get_r(Reg::R0), 0x7fff_ffff);
        assert!(core.psr.get_q());
    }

    #[test]
    fn test_qadd_keeps_q_sticky() {
        let mut core = Processor::new();
        core.psr.value = 0;
        core.psr.set_q(true);
        core.set_r(Reg::R1, 0x0000_0003);
        core.set_r(Reg::R2, 0x0000_0004);

        let instruction = Instruction::QADD {
            params: Reg3NoSetFlagsParams {
                rd: Reg::R0,
                rm: Reg::R1,
                rn: Reg::R2,
            },
        };
        core.execute_internal(&instruction).unwrap();

        assert_eq!(core.get_r(Reg::R0), 0x0000_0007);
        assert!(core.psr.get_q());
    }

    #[test]
    fn test_qsub_is_rm_minus_rn_and_saturates() {
        let mut core = Processor::new();
        core.psr.value = 0;
        core.psr.set_q(false);
        core.set_r(Reg::R1, 0x8000_0010);
        core.set_r(Reg::R2, 0x0000_0020);

        let instruction = Instruction::QSUB {
            params: Reg3NoSetFlagsParams {
                rd: Reg::R0,
                rm: Reg::R1,
                rn: Reg::R2,
            },
        };
        core.execute_internal(&instruction).unwrap();

        assert_eq!(core.get_r(Reg::R0), 0x8000_0000);
        assert!(core.psr.get_q());
    }

    #[test]
    fn test_qsub_without_saturation_leaves_q_clear() {
        let mut core = Processor::new();
        core.psr.value = 0;
        core.psr.set_q(false);
        core.set_r(Reg::R1, 0x0000_000a);
        core.set_r(Reg::R2, 0x0000_0003);

        let instruction = Instruction::QSUB {
            params: Reg3NoSetFlagsParams {
                rd: Reg::R0,
                rm: Reg::R1,
                rn: Reg::R2,
            },
        };
        core.execute_internal(&instruction).unwrap();

        assert_eq!(core.get_r(Reg::R0), 0x0000_0007);
        assert!(!core.psr.get_q());
    }
}
