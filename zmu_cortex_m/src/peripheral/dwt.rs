//!
//! Cortex Debug and Trace unit simulation
//!

use crate::Processor;
use crate::core::bits::Bits;

/// Register API to Debug and Trace peripheral
pub trait Dwt {
    ///
    /// write ctrl register value
    ///
    fn dwt_write_ctrl(&mut self, value: u32);

    ///
    /// write cycle counter value
    ///
    fn dwt_write_cyccnt(&mut self, value: u32);

    ///
    /// Clock dwt block ```cycles```.
    ///
    ///
    fn dwt_tick(&mut self, cycles: u32);
}

/// What the DWT cycle counter (CYCCNT) counts
#[derive(PartialEq, Eq, Debug, Copy, Clone, Default)]
pub enum CycleCounterMode {
    /// Processor clock cycles
    #[default]
    Cycles,
    /// One per executed instruction
    Instructions,
    /// The executing instruction's data bus transfers of a word or less.
    /// Instruction fetches and exception entry count none; exception return
    /// unstacking counts for the instruction that returns.
    DataAccesses,
}

const DWT_CTRL_CYCCNTENA: u32 = 1;

impl Processor {
    #[inline(always)]
    pub(crate) fn count_data_access(&self) {
        self.data_accesses
            .set(self.data_accesses.get().wrapping_add(1));
    }
}

impl Dwt for Processor {
    fn dwt_write_ctrl(&mut self, value: u32) {
        self.dwt_ctrl.set_bits(16..23, value.get_bits(16..23));
        self.dwt_ctrl.set_bits(0..13, value.get_bits(0..13));
    }

    fn dwt_write_cyccnt(&mut self, value: u32) {
        self.dwt_cyccnt = value;
    }

    #[inline(always)]
    fn dwt_tick(&mut self, cycles: u32) {
        self.dwt_cyccnt = self
            .dwt_cyccnt
            .wrapping_add(cycles * (self.dwt_ctrl & DWT_CTRL_CYCCNTENA));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::register::{BaseReg, Reg};
    use crate::core::reset::Reset;
    use crate::executor::Executor;

    #[test]
    fn test_dwt_tick() {
        // Arrange

        let mut processor = Processor::new();

        // Arrange
        processor.reset().unwrap();
        processor.dwt_write_cyccnt(0);

        // Act
        processor.dwt_write_ctrl(DWT_CTRL_CYCCNTENA);
        processor.dwt_tick(42);

        // Act
        assert_eq!(processor.dwt_cyccnt, 42);
    }

    const LDR_R1_R0: u16 = 0x6801;
    const PUSH_R0_R1: u16 = 0xb403;
    const NOP: u16 = 0xbf00;
    const SVC_0: u16 = 0xdf00;

    fn run(mode: CycleCounterMode, code: &[u16]) -> Processor {
        let mut image = vec![0_u8; 0x100];
        image[0..4].copy_from_slice(&0x2000_0100_u32.to_le_bytes());
        image[4..8].copy_from_slice(&0x0000_0041_u32.to_le_bytes());
        image[44..48].copy_from_slice(&0x0000_0081_u32.to_le_bytes());
        for (i, halfword) in code.iter().enumerate() {
            image[0x40 + 2 * i..0x42 + 2 * i].copy_from_slice(&halfword.to_le_bytes());
        }
        image[0x80..0x82].copy_from_slice(&0x4770_u16.to_le_bytes());

        let mut processor = Processor::new();
        processor.flash_memory(image.len(), &image);
        processor.reset().unwrap();
        processor.cycle_counter_mode(mode);
        processor.set_r(Reg::R0, 0x2000_0000);
        processor.dwt_write_ctrl(DWT_CTRL_CYCCNTENA);
        for _ in code {
            processor.step();
        }
        processor
    }

    #[test]
    fn test_cyccnt_counts_cycles_by_default() {
        assert_eq!(
            Processor::new().get_cycle_counter_mode(),
            CycleCounterMode::Cycles
        );

        let processor = run(CycleCounterMode::Cycles, &[LDR_R1_R0, PUSH_R0_R1, NOP]);

        assert_eq!(u64::from(processor.dwt_cyccnt), processor.cycle_count);
    }

    #[test]
    fn test_cyccnt_counts_instructions() {
        let processor = run(
            CycleCounterMode::Instructions,
            &[LDR_R1_R0, PUSH_R0_R1, NOP, NOP],
        );

        assert_eq!(processor.dwt_cyccnt, 4);
    }

    #[test]
    fn test_cyccnt_counts_data_accesses() {
        let processor = run(
            CycleCounterMode::DataAccesses,
            &[LDR_R1_R0, PUSH_R0_R1, NOP, NOP],
        );

        assert_eq!(processor.dwt_cyccnt, 3);
    }

    #[test]
    fn test_cyccnt_counts_exception_return_but_not_entry() {
        let mut processor = run(CycleCounterMode::DataAccesses, &[SVC_0]);
        assert_eq!(processor.get_pc(), 0x80);
        assert_eq!(processor.dwt_cyccnt, 0);

        processor.step();

        assert_eq!(processor.get_pc(), 0x42);
        assert_eq!(processor.dwt_cyccnt, 8);
    }
}
