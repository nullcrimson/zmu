use crate::Processor;

use crate::executor::{ExecuteSuccess, ExecutorHelper};

use super::ExecuteResult;
use crate::core::instruction::{Reg2UsizeParams, Reg3UsizeParams};
use crate::core::{
    bits::Bits,
    operation::{ror, sign_extend},
    register::BaseReg,
};
#[cfg(feature = "has-dsp-ext")]
use crate::core::{instruction::Reg3ShiftNoSetFlagsParams, operation::shift, register::Apsr};

/// Multiply operations
pub trait IsaPacking {
    fn exec_sxtb(&mut self, params: &Reg2UsizeParams) -> ExecuteResult;
    fn exec_sxth(&mut self, params: &Reg2UsizeParams) -> ExecuteResult;
    fn exec_uxtb(&mut self, params: &Reg2UsizeParams) -> ExecuteResult;
    fn exec_uxth(&mut self, params: &Reg2UsizeParams) -> ExecuteResult;
    fn exec_uxtab(&mut self, params: &Reg3UsizeParams) -> ExecuteResult;
    #[cfg(feature = "has-dsp-ext")]
    fn exec_sxtah(&mut self, params: &Reg3UsizeParams) -> ExecuteResult;
    #[cfg(feature = "has-dsp-ext")]
    fn exec_uxtah(&mut self, params: &Reg3UsizeParams) -> ExecuteResult;
    #[cfg(feature = "has-dsp-ext")]
    fn exec_uxtb16(&mut self, params: &Reg2UsizeParams) -> ExecuteResult;
    #[cfg(feature = "has-dsp-ext")]
    fn exec_pkh(&mut self, params: &Reg3ShiftNoSetFlagsParams, tbform: bool) -> ExecuteResult;
}

impl IsaPacking for Processor {
    fn exec_sxtb(&mut self, params: &Reg2UsizeParams) -> ExecuteResult {
        if self.condition_passed() {
            let rm = self.get_r(params.rm);
            let rotated = ror(rm, params.rotation);
            let result = sign_extend(rotated.get_bits(0..8), 7, 32) as u32;
            self.set_r(params.rd, result);
            return Ok(ExecuteSuccess::Taken { cycles: 1 });
        }
        Ok(ExecuteSuccess::NotTaken)
    }

    fn exec_sxth(&mut self, params: &Reg2UsizeParams) -> ExecuteResult {
        if self.condition_passed() {
            let rm = self.get_r(params.rm);
            let rotated = ror(rm, params.rotation);
            let result = sign_extend(rotated.get_bits(0..16), 15, 32) as u32;
            self.set_r(params.rd, result);
            return Ok(ExecuteSuccess::Taken { cycles: 1 });
        }
        Ok(ExecuteSuccess::NotTaken)
    }

    fn exec_uxtb(&mut self, params: &Reg2UsizeParams) -> ExecuteResult {
        if self.condition_passed() {
            let rm = self.get_r(params.rm);
            let rotated = ror(rm, params.rotation);
            self.set_r(params.rd, rotated.get_bits(0..8));
            return Ok(ExecuteSuccess::Taken { cycles: 1 });
        }
        Ok(ExecuteSuccess::NotTaken)
    }

    fn exec_uxth(&mut self, params: &Reg2UsizeParams) -> ExecuteResult {
        if self.condition_passed() {
            let rm = self.get_r(params.rm);
            let rotated = ror(rm, params.rotation);
            self.set_r(params.rd, rotated.get_bits(0..16));
            return Ok(ExecuteSuccess::Taken { cycles: 1 });
        }
        Ok(ExecuteSuccess::NotTaken)
    }

    fn exec_uxtab(&mut self, params: &Reg3UsizeParams) -> ExecuteResult {
        if self.condition_passed() {
            let rm = self.get_r(params.rm);
            let rotated = ror(rm, params.rotation);
            let rn = self.get_r(params.rn);
            let result = rn.wrapping_add(rotated.get_bits(0..8));
            self.set_r(params.rd, result);
            return Ok(ExecuteSuccess::Taken { cycles: 1 });
        }
        Ok(ExecuteSuccess::NotTaken)
    }

    #[cfg(feature = "has-dsp-ext")]
    fn exec_sxtah(&mut self, params: &Reg3UsizeParams) -> ExecuteResult {
        if self.condition_passed() {
            let rotated = ror(self.get_r(params.rm), params.rotation);
            let extended = sign_extend(rotated.get_bits(0..16), 15, 32) as u32;
            let result = self.get_r(params.rn).wrapping_add(extended);
            self.set_r(params.rd, result);
            return Ok(ExecuteSuccess::Taken { cycles: 1 });
        }
        Ok(ExecuteSuccess::NotTaken)
    }

    #[cfg(feature = "has-dsp-ext")]
    fn exec_uxtah(&mut self, params: &Reg3UsizeParams) -> ExecuteResult {
        if self.condition_passed() {
            let rotated = ror(self.get_r(params.rm), params.rotation);
            let result = self.get_r(params.rn).wrapping_add(rotated.get_bits(0..16));
            self.set_r(params.rd, result);
            return Ok(ExecuteSuccess::Taken { cycles: 1 });
        }
        Ok(ExecuteSuccess::NotTaken)
    }

    #[cfg(feature = "has-dsp-ext")]
    fn exec_uxtb16(&mut self, params: &Reg2UsizeParams) -> ExecuteResult {
        if self.condition_passed() {
            let rotated = ror(self.get_r(params.rm), params.rotation);
            let mut result: u32 = rotated.get_bits(0..8);
            result.set_bits(16..32, rotated.get_bits(16..24));
            self.set_r(params.rd, result);
            return Ok(ExecuteSuccess::Taken { cycles: 1 });
        }
        Ok(ExecuteSuccess::NotTaken)
    }

    #[cfg(feature = "has-dsp-ext")]
    fn exec_pkh(&mut self, params: &Reg3ShiftNoSetFlagsParams, tbform: bool) -> ExecuteResult {
        if self.condition_passed() {
            let operand2 = shift(
                self.get_r(params.rm),
                params.shift_t,
                params.shift_n as usize,
                self.psr.get_c(),
            );
            let rn = self.get_r(params.rn);
            let (bottom, top) = if tbform {
                (operand2, rn)
            } else {
                (rn, operand2)
            };
            let mut result: u32 = bottom.get_bits(0..16);
            result.set_bits(16..32, top.get_bits(16..32));
            self.set_r(params.rd, result);
            return Ok(ExecuteSuccess::Taken { cycles: 1 });
        }
        Ok(ExecuteSuccess::NotTaken)
    }
}

#[cfg(all(test, feature = "has-dsp-ext"))]
mod tests {
    use crate::Processor;
    use crate::core::{
        instruction::{
            Instruction, Reg2UsizeParams, Reg3ShiftNoSetFlagsParams, Reg3UsizeParams, SRType,
        },
        register::{BaseReg, Reg},
    };
    use crate::executor::ExecutorHelper;

    #[test]
    fn test_uxtah_rotates_and_wraps() {
        let mut core = Processor::new();
        core.set_r(Reg::R1, 0xffff_fff0);
        core.set_r(Reg::R2, 0x1234_abcd);

        let instruction = Instruction::UXTAH {
            params: Reg3UsizeParams {
                rd: Reg::R0,
                rn: Reg::R1,
                rm: Reg::R2,
                rotation: 8,
            },
        };
        core.execute_internal(&instruction).unwrap();

        assert_eq!(core.get_r(Reg::R0), 0x0000_349b);
    }

    #[test]
    fn test_sxtah_rotates_and_sign_extends() {
        let mut core = Processor::new();
        core.set_r(Reg::R1, 0x0000_0010);
        core.set_r(Reg::R2, 0x8001_1234);

        let instruction = Instruction::SXTAH {
            params: Reg3UsizeParams {
                rd: Reg::R0,
                rn: Reg::R1,
                rm: Reg::R2,
                rotation: 16,
            },
        };
        core.execute_internal(&instruction).unwrap();

        assert_eq!(core.get_r(Reg::R0), 0xffff_8011);
    }

    #[test]
    fn test_uxtb16_rotates_and_extracts_bytes_0_and_2() {
        let mut core = Processor::new();
        core.set_r(Reg::R1, 0x1122_3344);

        let instruction = Instruction::UXTB16 {
            params: Reg2UsizeParams {
                rd: Reg::R0,
                rm: Reg::R1,
                rotation: 24,
            },
        };
        core.execute_internal(&instruction).unwrap();

        assert_eq!(core.get_r(Reg::R0), 0x0033_0011);
    }

    #[test]
    fn test_pkhbt_takes_top_from_shifted_rm() {
        let mut core = Processor::new();
        core.set_r(Reg::R1, 0x1111_2222);
        core.set_r(Reg::R2, 0x0000_abcd);

        let instruction = Instruction::PKHBT {
            params: Reg3ShiftNoSetFlagsParams {
                rd: Reg::R0,
                rn: Reg::R1,
                rm: Reg::R2,
                shift_t: SRType::LSL,
                shift_n: 16,
            },
        };
        core.execute_internal(&instruction).unwrap();

        assert_eq!(core.get_r(Reg::R0), 0xabcd_2222);
    }

    #[test]
    fn test_pkhtb_asr_32_takes_bottom_from_sign_fill() {
        let mut core = Processor::new();
        core.set_r(Reg::R1, 0x1111_2222);
        core.set_r(Reg::R2, 0x8000_0000);

        let instruction = Instruction::PKHTB {
            params: Reg3ShiftNoSetFlagsParams {
                rd: Reg::R0,
                rn: Reg::R1,
                rm: Reg::R2,
                shift_t: SRType::ASR,
                shift_n: 32,
            },
        };
        core.execute_internal(&instruction).unwrap();

        assert_eq!(core.get_r(Reg::R0), 0x1111_ffff);
    }
}
