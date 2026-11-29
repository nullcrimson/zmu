use super::*;

#[test]
fn test_decode_bfc() {
    //  f36f 011f       bfc     r1, #0, #32
    assert_eq!(
        decode_32(0xf36f_011f),
        Instruction::BFC {
            params: BfcParams {
                rd: Reg::R1,
                lsbit: 0,
                msbit: 31,
            }
        }
    );
}

#[test]
fn test_decode_bfi_w() {
    // 0xf363_0407 BFI R4, R3, #0, #8
    assert_eq!(
        decode_32(0xf363_0407),
        Instruction::BFI {
            params: BfiParams {
                rd: Reg::R4,
                rn: Reg::R3,
                lsbit: 0,
                width: 8,
            }
        }
    );
}

#[test]
fn test_decode_clz_w() {
    //0xfab0_f180 -> CLZ R1, R0
    assert_eq!(
        decode_32(0xfab0_f180),
        Instruction::CLZ {
            params: Reg2RdRmParams {
                rd: Reg::R1,
                rm: Reg::R0,
            }
        }
    );
}

#[test]
fn test_decode_sbfx() {
    // SBFX    r3, r3, #0, #1
    assert_eq!(
        decode_32(0xf343_0300),
        Instruction::SBFX {
            params: BfxParams {
                rd: Reg::R3,
                rn: Reg::R3,
                lsb: 0,
                widthminus1: 0,
            }
        }
    );
}

#[test]
fn test_decode_sxth_reg() {
    // SXTH R1,R1
    match decode_16(0xb209) {
        Instruction::SXTH { params, thumb32 } => {
            assert_eq!(params.rd, Reg::R1);
            assert_eq!(params.rm, Reg::R1);
            assert!(!thumb32);
            assert_eq!(params.rotation, 0);
        }
        _ => {
            unreachable!();
        }
    }
}

#[test]
fn test_decode_sxth_w() {
    // SXTH.W R10, R10
    assert_eq!(
        decode_32(0xfa0f_fa8a),
        Instruction::SXTH {
            params: Reg2UsizeParams {
                rd: Reg::R10,
                rm: Reg::R10,
                rotation: 0
            },
            thumb32: true,
        }
    );
}

#[test]
#[cfg(feature = "has-dsp-ext")]
fn test_decode_uadd8() {
    // fa82 f24c       uadd8   r2, r2, ip
    assert_eq!(
        decode_32(0xfa82_f24c),
        Instruction::UADD8 {
            params: Reg3NoSetFlagsParams {
                rd: Reg::R2,
                rn: Reg::R2,
                rm: Reg::R12,
            }
        }
    );
}

// Without the DSP extension the UADD8 encoding is not in the decoder table;
// it must fall through to UDF so that non-DSP builds treat it as undefined.
#[test]
#[cfg(not(feature = "has-dsp-ext"))]
fn test_decode_uadd8_without_dsp_ext_is_udf() {
    // fa82 f24c  UADD8 R2, R2, IP  — DSP-only encoding
    match decode_32(0xfa82_f24c) {
        Instruction::UDF { thumb32, .. } => assert!(thumb32),
        other => panic!("expected UDF for UADD8 encoding without DSP extension, got {other:?}"),
    }
}

#[test]
fn test_decode_ubfx() {
    // UBFX R1, R0, #1, #1
    assert_eq!(
        decode_32(0xf3c0_0140),
        Instruction::UBFX {
            params: BfxParams {
                rd: Reg::R1,
                rn: Reg::R0,
                lsb: 1,
                widthminus1: 0,
            }
        }
    );
}

#[test]
fn test_decode_uxtab_() {
    //0xfa54_f480 UXTAB.W R4, R4, R0

    assert_eq!(
        decode_32(0xfa54_f480),
        Instruction::UXTAB {
            params: Reg3UsizeParams {
                rd: Reg::R4,
                rn: Reg::R4,
                rm: Reg::R0,
                rotation: 0
            }
        }
    );
}

#[test]
fn test_decode_uxtb() {
    // UXTB R1,R1
    match decode_16(0xb2c9) {
        Instruction::UXTB { params, thumb32 } => {
            assert!(params.rd == Reg::R1);
            assert!(params.rm == Reg::R1);
            assert!(!thumb32);
            assert!(params.rotation == 0);
        }
        _ => {
            unreachable!();
        }
    }
}

#[test]
fn test_decode_uxtb_w() {
    //0xfa5f_f989 UXTB.W R9, R9
    assert_eq!(
        decode_32(0xfa5f_f989),
        Instruction::UXTB {
            params: Reg2UsizeParams {
                rd: Reg::R9,
                rm: Reg::R9,
                rotation: 0,
            },
            thumb32: true,
        }
    );
}

#[test]
#[cfg(feature = "has-dsp-ext")]
fn test_decode_uqadd8() {
    // 0xfa82_f153 -> UQADD8 R1, R2, R3
    assert_eq!(
        decode_32(0xfa82_f153),
        Instruction::UQADD8 {
            params: Reg3NoSetFlagsParams {
                rd: Reg::R1,
                rn: Reg::R2,
                rm: Reg::R3,
            }
        }
    );
}

#[test]
#[cfg(feature = "has-dsp-ext")]
fn test_decode_uqadd16() {
    // 0xfa95_f456 -> UQADD16 R4, R5, R6
    assert_eq!(
        decode_32(0xfa95_f456),
        Instruction::UQADD16 {
            params: Reg3NoSetFlagsParams {
                rd: Reg::R4,
                rn: Reg::R5,
                rm: Reg::R6,
            }
        }
    );
}

#[test]
#[cfg(feature = "has-dsp-ext")]
fn test_decode_uqsub8() {
    // 0xfac8_f759 -> UQSUB8 R7, R8, R9
    assert_eq!(
        decode_32(0xfac8_f759),
        Instruction::UQSUB8 {
            params: Reg3NoSetFlagsParams {
                rd: Reg::R7,
                rn: Reg::R8,
                rm: Reg::R9,
            }
        }
    );
}

#[test]
#[cfg(feature = "has-dsp-ext")]
fn test_decode_uqsub16() {
    // 0xfadb_fa5c -> UQSUB16 R10, R11, R12
    assert_eq!(
        decode_32(0xfadb_fa5c),
        Instruction::UQSUB16 {
            params: Reg3NoSetFlagsParams {
                rd: Reg::R10,
                rn: Reg::R11,
                rm: Reg::R12,
            }
        }
    );
}

#[test]
#[cfg(feature = "has-dsp-ext")]
fn test_decode_qadd16() {
    // 0xfa97_f618 -> QADD16 R6, R7, R8
    assert_eq!(
        decode_32(0xfa97_f618),
        Instruction::QADD16 {
            params: Reg3NoSetFlagsParams {
                rd: Reg::R6,
                rn: Reg::R7,
                rm: Reg::R8,
            }
        }
    );
}

#[test]
#[cfg(feature = "has-dsp-ext")]
fn test_decode_qsub16() {
    // 0xfada_f91b -> QSUB16 R9, R10, R11
    assert_eq!(
        decode_32(0xfada_f91b),
        Instruction::QSUB16 {
            params: Reg3NoSetFlagsParams {
                rd: Reg::R9,
                rn: Reg::R10,
                rm: Reg::R11,
            }
        }
    );
}

#[test]
#[cfg(feature = "has-dsp-ext")]
fn test_decode_qadd() {
    // 0xfa82_f081 -> QADD R0, R1, R2 (Rd, Rm, Rn)
    assert_eq!(
        decode_32(0xfa82_f081),
        Instruction::QADD {
            params: Reg3NoSetFlagsParams {
                rd: Reg::R0,
                rn: Reg::R2,
                rm: Reg::R1,
            }
        }
    );
}

#[test]
#[cfg(feature = "has-dsp-ext")]
fn test_decode_qsub() {
    // 0xfa85_f3a4 -> QSUB R3, R4, R5 (Rd, Rm, Rn)
    assert_eq!(
        decode_32(0xfa85_f3a4),
        Instruction::QSUB {
            params: Reg3NoSetFlagsParams {
                rd: Reg::R3,
                rn: Reg::R5,
                rm: Reg::R4,
            }
        }
    );
}

#[test]
#[cfg(feature = "has-dsp-ext")]
fn test_decode_qadd_rd_sp_is_udf() {
    // 0xfa82_fd81 -> QADD SP, R1, R2 (UNPREDICTABLE)
    match decode_32(0xfa82_fd81) {
        Instruction::UDF { thumb32, .. } => assert!(thumb32),
        other => panic!("expected UDF, got {other:?}"),
    }
}

#[test]
#[cfg(feature = "has-dsp-ext")]
fn test_decode_uxtah() {
    // 0xfa11_f092 -> UXTAH R0, R1, R2, ROR #8
    assert_eq!(
        decode_32(0xfa11_f092),
        Instruction::UXTAH {
            params: Reg3UsizeParams {
                rd: Reg::R0,
                rn: Reg::R1,
                rm: Reg::R2,
                rotation: 8,
            }
        }
    );
}

#[test]
#[cfg(feature = "has-dsp-ext")]
fn test_decode_sxtah() {
    // 0xfa04_f3a5 -> SXTAH R3, R4, R5, ROR #16
    assert_eq!(
        decode_32(0xfa04_f3a5),
        Instruction::SXTAH {
            params: Reg3UsizeParams {
                rd: Reg::R3,
                rn: Reg::R4,
                rm: Reg::R5,
                rotation: 16,
            }
        }
    );
}

#[test]
#[cfg(feature = "has-dsp-ext")]
fn test_decode_uxtah_rn_sp_is_udf() {
    // 0xfa1d_f092 -> UXTAH R0, SP, R2, ROR #8 (UNPREDICTABLE)
    match decode_32(0xfa1d_f092) {
        Instruction::UDF { thumb32, .. } => assert!(thumb32),
        other => panic!("expected UDF, got {other:?}"),
    }
}

#[test]
#[cfg(feature = "has-dsp-ext")]
fn test_decode_uxtb16() {
    // 0xfa3f_f6b7 -> UXTB16 R6, R7, ROR #24
    assert_eq!(
        decode_32(0xfa3f_f6b7),
        Instruction::UXTB16 {
            params: Reg2UsizeParams {
                rd: Reg::R6,
                rm: Reg::R7,
                rotation: 24,
            }
        }
    );
}

#[test]
#[cfg(feature = "has-dsp-ext")]
fn test_decode_pkhbt() {
    // 0xeac1_1042 -> PKHBT R0, R1, R2, LSL #5
    assert_eq!(
        decode_32(0xeac1_1042),
        Instruction::PKHBT {
            params: Reg3ShiftNoSetFlagsParams {
                rd: Reg::R0,
                rn: Reg::R1,
                rm: Reg::R2,
                shift_t: SRType::LSL,
                shift_n: 5,
            }
        }
    );
}

#[test]
#[cfg(feature = "has-dsp-ext")]
fn test_decode_pkhtb() {
    // 0xeac4_13e5 -> PKHTB R3, R4, R5, ASR #7
    assert_eq!(
        decode_32(0xeac4_13e5),
        Instruction::PKHTB {
            params: Reg3ShiftNoSetFlagsParams {
                rd: Reg::R3,
                rn: Reg::R4,
                rm: Reg::R5,
                shift_t: SRType::ASR,
                shift_n: 7,
            }
        }
    );
}

#[test]
#[cfg(feature = "has-dsp-ext")]
fn test_decode_pkhtb_asr_32() {
    // 0xeac4_0325 -> PKHTB R3, R4, R5, ASR #32
    assert_eq!(
        decode_32(0xeac4_0325),
        Instruction::PKHTB {
            params: Reg3ShiftNoSetFlagsParams {
                rd: Reg::R3,
                rn: Reg::R4,
                rm: Reg::R5,
                shift_t: SRType::ASR,
                shift_n: 32,
            }
        }
    );
}

#[test]
#[cfg(feature = "has-dsp-ext")]
fn test_decode_pkh_s_set_is_udf() {
    // 0xead1_1042 -> PKHBT with S == 1 (UNDEFINED)
    match decode_32(0xead1_1042) {
        Instruction::UDF { thumb32, .. } => assert!(thumb32),
        other => panic!("expected UDF, got {other:?}"),
    }
}

#[test]
#[cfg(feature = "has-dsp-ext")]
fn test_decode_pkh_t_set_is_udf() {
    // 0xeac1_1052 -> PKHBT with T == 1 (UNDEFINED)
    match decode_32(0xeac1_1052) {
        Instruction::UDF { thumb32, .. } => assert!(thumb32),
        other => panic!("expected UDF, got {other:?}"),
    }
}

#[test]
fn test_decode_rbit() {
    // 0xfa92_f1a2 -> RBIT R1, R2
    assert_eq!(
        decode_32(0xfa92_f1a2),
        Instruction::RBIT {
            params: Reg2RdRmParams {
                rd: Reg::R1,
                rm: Reg::R2,
            }
        }
    );
}

#[test]
fn test_decode_rbit_inconsistent_rm_is_udf() {
    // 0xfa93_f1a2 -> RBIT with Rm fields 3 and 2 (UNPREDICTABLE)
    match decode_32(0xfa93_f1a2) {
        Instruction::UDF { thumb32, .. } => assert!(thumb32),
        other => panic!("expected UDF, got {other:?}"),
    }
}

#[test]
fn test_decode_usat_lsl() {
    // 0xf384_131f -> USAT R3, #31, R4, LSL #4
    assert_eq!(
        decode_32(0xf384_131f),
        Instruction::USAT {
            params: Reg2SatParams {
                rd: Reg::R3,
                rn: Reg::R4,
                saturate_to: 31,
                shift_t: SRType::LSL,
                shift_n: 4,
            }
        }
    );
}

#[test]
fn test_decode_usat_asr() {
    // 0xf3a6_05d0 -> USAT R5, #16, R6, ASR #3
    assert_eq!(
        decode_32(0xf3a6_05d0),
        Instruction::USAT {
            params: Reg2SatParams {
                rd: Reg::R5,
                rn: Reg::R6,
                saturate_to: 16,
                shift_t: SRType::ASR,
                shift_n: 3,
            }
        }
    );
}

#[test]
#[cfg(feature = "has-dsp-ext")]
fn test_decode_usat16() {
    // 0xf3a8_070a -> USAT16 R7, #10, R8
    assert_eq!(
        decode_32(0xf3a8_070a),
        Instruction::USAT16 {
            params: Reg2Sat16Params {
                rd: Reg::R7,
                rn: Reg::R8,
                saturate_to: 10,
            }
        }
    );
}

#[test]
#[cfg(not(feature = "has-dsp-ext"))]
fn test_decode_usat16_without_dsp_ext_is_udf() {
    // 0xf3a8_070a -> USAT16 R7, #10, R8 (DSP-only encoding)
    match decode_32(0xf3a8_070a) {
        Instruction::UDF { thumb32, .. } => assert!(thumb32),
        other => panic!("expected UDF, got {other:?}"),
    }
}
