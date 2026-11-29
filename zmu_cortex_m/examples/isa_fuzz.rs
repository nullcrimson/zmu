//!
//! Differential test of instruction results and flags against a model taken
//! from the Arm pseudocode, over random and edge operands.
//!
//! Needs llvm-mc on PATH to assemble the cases:
//! `cargo run --example isa_fuzz --no-default-features --features armv7em -- [trials]`
//!
use std::io::Write;
use std::process::{self, Command, Stdio};

use zmu_cortex_m::{
    Processor,
    core::{register::BaseReg, register::Reg, reset::Reset},
    executor::Executor,
    memory::map::MemoryMapConfig,
};

const FLASH: u32 = 0x0800_0000;
const CODE: u32 = 0x100;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct F {
    n: bool,
    z: bool,
    c: bool,
    v: bool,
}

impl F {
    fn bits(self) -> u32 {
        (u32::from(self.n) << 31)
            | (u32::from(self.z) << 30)
            | (u32::from(self.c) << 29)
            | (u32::from(self.v) << 28)
    }
    fn of(psr: u32) -> Self {
        F {
            n: psr >> 31 & 1 == 1,
            z: psr >> 30 & 1 == 1,
            c: psr >> 29 & 1 == 1,
            v: psr >> 28 & 1 == 1,
        }
    }
    fn nz(self, r: u32) -> Self {
        F {
            n: r >> 31 == 1,
            z: r == 0,
            ..self
        }
    }
}

fn add_c(x: u32, y: u32, c: bool) -> (u32, bool, bool) {
    let u = u64::from(x) + u64::from(y) + u64::from(c);
    let s = i64::from(x as i32) + i64::from(y as i32) + i64::from(c);
    let r = u as u32;
    (r, u64::from(r) != u, i64::from(r as i32) != s)
}

fn lsl_c(x: u32, n: u32, c: bool) -> (u32, bool) {
    match n {
        0 => (x, c),
        1..=31 => (x << n, (x >> (32 - n)) & 1 == 1),
        32 => (0, x & 1 == 1),
        _ => (0, false),
    }
}

fn lsr_c(x: u32, n: u32, c: bool) -> (u32, bool) {
    match n {
        0 => (x, c),
        1..=31 => (x >> n, (x >> (n - 1)) & 1 == 1),
        32 => (0, x >> 31 == 1),
        _ => (0, false),
    }
}

fn asr_c(x: u32, n: u32, c: bool) -> (u32, bool) {
    match n {
        0 => (x, c),
        1..=31 => (((x as i32) >> n) as u32, (x >> (n - 1)) & 1 == 1),
        _ => (((x as i32) >> 31) as u32, x >> 31 == 1),
    }
}

fn ror(x: u32, n: u32) -> u32 {
    x.rotate_right(n % 32)
}

fn cond(c: &str, f: F) -> bool {
    match c {
        "eq" => f.z,
        "ne" => !f.z,
        "hs" => f.c,
        "lo" => !f.c,
        "mi" => f.n,
        "pl" => !f.n,
        "ge" => f.n == f.v,
        "lt" => f.n != f.v,
        "gt" => !f.z && f.n == f.v,
        "le" => f.z || f.n != f.v,
        _ => unreachable!("{c}"),
    }
}

fn model(case: &str, r: [u32; 4], f: F) -> ([u32; 4], F) {
    let mut o = r;
    let mut g = f;
    let [r0, r1, r2, r3] = r;
    match case {
        "adcs.w r0, r1, r2" | "adcs r0, r1" => {
            let (a, b) = if case.ends_with("r2") {
                (r1, r2)
            } else {
                (r0, r1)
            };
            let (x, c, v) = add_c(a, b, f.c);
            o[0] = x;
            g = F { c, v, ..f.nz(x) };
        }
        "adc.w r0, r1, r2" => o[0] = add_c(r1, r2, f.c).0,
        "adc.w r0, r1, r2, asr #31" => o[0] = add_c(r1, ((r2 as i32) >> 31) as u32, f.c).0,
        "sbcs.w r0, r1, r2" | "sbcs r0, r1" => {
            let (a, b) = if case.ends_with("r2") {
                (r1, r2)
            } else {
                (r0, r1)
            };
            let (x, c, v) = add_c(a, !b, f.c);
            o[0] = x;
            g = F { c, v, ..f.nz(x) };
        }
        "sbc.w r0, r1, r2" => o[0] = add_c(r1, !r2, f.c).0,
        "sbc.w r0, r1, r1, asr #31" => o[0] = add_c(r1, !(((r1 as i32) >> 31) as u32), f.c).0,
        "adds.w r0, r1, r2"
        | "subs.w r0, r1, r2"
        | "rsbs.w r0, r1, r2"
        | "rsbs.w r0, r1, #0"
        | "cmn.w r1, r2"
        | "cmn r1, r2"
        | "cmp.w r1, r2"
        | "adds.w r0, r1, r2, lsl #3"
        | "subs.w r0, r1, r2, asr #2" => {
            let (x, c, v) = match case {
                "adds.w r0, r1, r2" | "cmn.w r1, r2" | "cmn r1, r2" => add_c(r1, r2, false),
                "adds.w r0, r1, r2, lsl #3" => add_c(r1, r2 << 3, false),
                "subs.w r0, r1, r2" | "cmp.w r1, r2" => add_c(r1, !r2, true),
                "subs.w r0, r1, r2, asr #2" => add_c(r1, !(((r2 as i32) >> 2) as u32), true),
                "rsbs.w r0, r1, r2" => add_c(r2, !r1, true),
                _ => add_c(0, !r1, true),
            };
            if !case.starts_with("cm") {
                o[0] = x;
            }
            g = F { c, v, ..f.nz(x) };
        }
        "rsb.w r0, r1, r2, lsl #2" => o[0] = (r2 << 2).wrapping_sub(r1),
        "rrx r0, r1" => o[0] = (u32::from(f.c) << 31) | (r1 >> 1),
        "rrxs r0, r1" => {
            o[0] = (u32::from(f.c) << 31) | (r1 >> 1);
            g = F {
                c: r1 & 1 == 1,
                ..f.nz(o[0])
            };
        }
        "umlal r0, r1, r2, r3" | "smlal r0, r1, r2, r3" => {
            let acc = (u64::from(r1) << 32) | u64::from(r0);
            let p = if case.starts_with('u') {
                u64::from(r2) * u64::from(r3)
            } else {
                (i64::from(r2 as i32) * i64::from(r3 as i32)) as u64
            };
            let s = acc.wrapping_add(p);
            o[0] = s as u32;
            o[1] = (s >> 32) as u32;
        }
        "umull r0, r1, r2, r3" | "smull r0, r1, r2, r3" => {
            let p = if case.starts_with('u') {
                u64::from(r2) * u64::from(r3)
            } else {
                (i64::from(r2 as i32) * i64::from(r3 as i32)) as u64
            };
            o[0] = p as u32;
            o[1] = (p >> 32) as u32;
        }
        "mla r0, r1, r2, r3" => o[0] = r1.wrapping_mul(r2).wrapping_add(r3),
        "mls r0, r1, r2, r3" => o[0] = r3.wrapping_sub(r1.wrapping_mul(r2)),
        "muls r0, r1" => {
            o[0] = r0.wrapping_mul(r1);
            g = f.nz(o[0]);
        }
        "asrs.w r0, r1, #7" | "asrs r0, r1, #32" | "asrs r0, r1, #31" | "lsrs r0, r1, #32"
        | "lsls.w r0, r1, #3" | "lsrs.w r0, r1, #9" | "asrs.w r0, r1, r2" | "lsls.w r0, r1, r2"
        | "lsrs.w r0, r1, r2" | "lsls r0, r1" | "lsrs r0, r1" | "asrs r0, r1" => {
            let (op, x, n) = match case {
                "asrs.w r0, r1, #7" => ('a', r1, 7),
                "asrs r0, r1, #32" => ('a', r1, 32),
                "asrs r0, r1, #31" => ('a', r1, 31),
                "lsrs r0, r1, #32" => ('r', r1, 32),
                "lsls.w r0, r1, #3" => ('l', r1, 3),
                "lsrs.w r0, r1, #9" => ('r', r1, 9),
                "asrs.w r0, r1, r2" => ('a', r1, r2 & 0xff),
                "lsls.w r0, r1, r2" => ('l', r1, r2 & 0xff),
                "lsrs.w r0, r1, r2" => ('r', r1, r2 & 0xff),
                "lsls r0, r1" => ('l', r0, r1 & 0xff),
                "lsrs r0, r1" => ('r', r0, r1 & 0xff),
                _ => ('a', r0, r1 & 0xff),
            };
            let (x, c) = match op {
                'a' => asr_c(x, n, f.c),
                'l' => lsl_c(x, n, f.c),
                _ => lsr_c(x, n, f.c),
            };
            o[0] = x;
            g = F { c, ..f.nz(x) };
        }
        "ands.w r0, r1, r2, lsl #1"
        | "orrs.w r0, r1, r2, lsr #3"
        | "bics.w r0, r1, r2, asr #3"
        | "eors.w r0, r1, r2, lsr #32"
        | "tst.w r1, r2, lsl #3"
        | "mvns.w r0, r1, lsl #3" => {
            let (s, c) = match case {
                "ands.w r0, r1, r2, lsl #1" => lsl_c(r2, 1, f.c),
                "orrs.w r0, r1, r2, lsr #3" => lsr_c(r2, 3, f.c),
                "bics.w r0, r1, r2, asr #3" => asr_c(r2, 3, f.c),
                "eors.w r0, r1, r2, lsr #32" => lsr_c(r2, 32, f.c),
                "tst.w r1, r2, lsl #3" => lsl_c(r2, 3, f.c),
                _ => lsl_c(r1, 3, f.c),
            };
            let x = match &case[..3] {
                "and" | "tst" => r1 & s,
                "orr" => r1 | s,
                "bic" => r1 & !s,
                "eor" => r1 ^ s,
                _ => !s,
            };
            if !case.starts_with("tst") {
                o[0] = x;
            }
            g = F { c, ..f.nz(x) };
        }
        "ands.w r0, r1, #0x80000000" | "orrs.w r0, r1, #0xff000000" | "eors.w r0, r1, #0xff" => {
            let (imm, c) = match case {
                "ands.w r0, r1, #0x80000000" => (0x8000_0000, true),
                "orrs.w r0, r1, #0xff000000" => (0xff00_0000, true),
                _ => (0xff, f.c),
            };
            let x = match &case[..3] {
                "and" => r1 & imm,
                "orr" => r1 | imm,
                _ => r1 ^ imm,
            };
            o[0] = x;
            g = F { c, ..f.nz(x) };
        }
        "sbfx r0, r1, #3, #9" => o[0] = (((r1 << (32 - 12)) as i32) >> (32 - 9)) as u32,
        "ubfx r0, r1, #3, #9" => o[0] = (r1 >> 3) & 0x1ff,
        "clz r0, r1" => o[0] = r1.leading_zeros(),
        "sxth r0, r1" => o[0] = (r1 as u16 as i16 as i32) as u32,
        "sxth.w r0, r1, ror #8" => o[0] = (ror(r1, 8) as u16 as i16 as i32) as u32,
        "uxth r0, r1" => o[0] = r1 & 0xffff,
        "uxtb r0, r1" => o[0] = r1 & 0xff,
        "udiv r0, r1, r2" => o[0] = r1.checked_div(r2).unwrap_or(0),
        "sdiv r0, r1, r2" => {
            o[0] = if r2 == 0 {
                0
            } else {
                (r1 as i32).wrapping_div(r2 as i32) as u32
            }
        }
        "mvn r0, #1" => o[0] = !1,
        "mvns r0, #1" => {
            o[0] = !1;
            g = f.nz(o[0]);
        }
        "adds r0, r1, r2" => {
            let (x, c, v) = add_c(r1, r2, false);
            o[0] = x;
            g = F { c, v, ..f.nz(x) };
        }
        "negs r0, r1" => {
            let (x, c, v) = add_c(0, !r1, true);
            o[0] = x;
            g = F { c, v, ..f.nz(x) };
        }
        "smmul r0, r1, r2" => o[0] = ((i64::from(r1 as i32) * i64::from(r2 as i32)) >> 32) as u32,
        _ => {
            let lines: Vec<&str> = case.split("; ").collect();
            let (it, body) = (lines[0], &lines[1..]);
            let mut words = it.split_whitespace();
            let mask = words.next().unwrap().trim_start_matches("it");
            let first = words.next().unwrap();
            let mut pattern = vec![true];
            for ch in mask.chars() {
                pattern.push(ch == 't');
            }
            let inv = |c: &str| match c {
                "eq" => "ne",
                "ne" => "eq",
                "hs" => "lo",
                "lo" => "hs",
                "mi" => "pl",
                "pl" => "mi",
                "ge" => "lt",
                "lt" => "ge",
                "gt" => "le",
                _ => "gt",
            };
            for (line, then) in body.iter().zip(pattern) {
                let c = if then { first } else { inv(first) };
                if !cond(c, f) {
                    continue;
                }
                let x = match *line {
                    _ if line.contains("asr") && line.ends_with("#2") => {
                        ((o[1] as i32) >> 2) as u32
                    }
                    _ if line.contains("asr") && line.ends_with("r0, r1") => {
                        asr_c(o[0], o[1] & 0xff, f.c).0
                    }
                    _ if line.contains("lsl") && line.ends_with("#3") => o[1] << 3,
                    _ if line.contains("lsr") && line.ends_with("#3") => o[1] >> 3,
                    _ if line.contains("mov") && line.ends_with("#1") => 1,
                    _ if line.contains("rsb") && line.ends_with("#0") => 0u32.wrapping_sub(o[1]),
                    _ if line.contains("add") && line.ends_with("r0, r1") => {
                        o[0].wrapping_add(o[1])
                    }
                    _ if line.contains("mvn") => !o[1],
                    _ => unreachable!("{line}"),
                };
                o[0] = x;
            }
        }
    }
    (o, g)
}

const CASES: &[&str] = &[
    "adcs.w r0, r1, r2",
    "adc.w r0, r1, r2",
    "adcs r0, r1",
    "adc.w r0, r1, r2, asr #31",
    "sbcs.w r0, r1, r2",
    "sbc.w r0, r1, r2",
    "sbcs r0, r1",
    "sbc.w r0, r1, r1, asr #31",
    "adds.w r0, r1, r2",
    "adds.w r0, r1, r2, lsl #3",
    "subs.w r0, r1, r2",
    "subs.w r0, r1, r2, asr #2",
    "rsbs.w r0, r1, r2",
    "rsbs.w r0, r1, #0",
    "rsb.w r0, r1, r2, lsl #2",
    "cmn.w r1, r2",
    "cmn r1, r2",
    "cmp.w r1, r2",
    "rrx r0, r1",
    "rrxs r0, r1",
    "umlal r0, r1, r2, r3",
    "smlal r0, r1, r2, r3",
    "umull r0, r1, r2, r3",
    "smull r0, r1, r2, r3",
    "mla r0, r1, r2, r3",
    "mls r0, r1, r2, r3",
    "muls r0, r1",
    "asrs.w r0, r1, #7",
    "asrs r0, r1, #32",
    "asrs r0, r1, #31",
    "lsrs r0, r1, #32",
    "lsls.w r0, r1, #3",
    "lsrs.w r0, r1, #9",
    "asrs.w r0, r1, r2",
    "lsls.w r0, r1, r2",
    "lsrs.w r0, r1, r2",
    "lsls r0, r1",
    "lsrs r0, r1",
    "asrs r0, r1",
    "ands.w r0, r1, r2, lsl #1",
    "orrs.w r0, r1, r2, lsr #3",
    "bics.w r0, r1, r2, asr #3",
    "eors.w r0, r1, r2, lsr #32",
    "tst.w r1, r2, lsl #3",
    "mvns.w r0, r1, lsl #3",
    "ands.w r0, r1, #0x80000000",
    "orrs.w r0, r1, #0xff000000",
    "eors.w r0, r1, #0xff",
    "sbfx r0, r1, #3, #9",
    "ubfx r0, r1, #3, #9",
    "clz r0, r1",
    "sxth r0, r1",
    "sxth.w r0, r1, ror #8",
    "uxth r0, r1",
    "uxtb r0, r1",
    "udiv r0, r1, r2",
    "sdiv r0, r1, r2",
    "mvn r0, #1",
    "mvns r0, #1",
    "adds r0, r1, r2",
    "negs r0, r1",
    "smmul r0, r1, r2",
    "it ge; asrge r0, r1, #2",
    "it lt; asrlt r0, r1",
    "it lt; movlt r0, #1",
    "ite eq; lsleq r0, r1, #3; lsrne r0, r1, #3",
    "it ne; addne r0, r1",
    "it hs; rsbhs.w r0, r1, #0",
    "it mi; rsbmi r0, r1, #0",
    "it gt; mvngt r0, r1",
    "itt le; movle r0, #1; lslle r0, r1, #3",
];

fn assemble(line: &str) -> Vec<u8> {
    let mut child = Command::new("llvm-mc")
        .args([
            "-triple=thumbv7em-none-eabi",
            "-mattr=+dsp",
            "-show-encoding",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| {
            eprintln!("isa_fuzz assembles its cases with llvm-mc, which must be on PATH: {e}");
            process::exit(2)
        });
    let text = line.replace("; ", "\n") + "\n";
    child
        .stdin
        .take()
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "{line}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut bytes = Vec::new();
    for l in String::from_utf8_lossy(&out.stdout).lines() {
        if let Some(at) = l.find("encoding: [") {
            for b in l[at + 11..].trim_end_matches(']').split(',') {
                bytes.push(u8::from_str_radix(b.trim().trim_start_matches("0x"), 16).unwrap());
            }
        }
    }
    bytes
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as u32
    }
    fn value(&mut self) -> u32 {
        const EDGE: [u32; 16] = [
            0,
            1,
            2,
            3,
            7,
            8,
            31,
            32,
            33,
            255,
            256,
            0x7fff,
            0x8000,
            0x7fff_ffff,
            0x8000_0000,
            0xffff_ffff,
        ];
        match self.next() % 4 {
            0 => EDGE[(self.next() % 16) as usize],
            1 => self.next() & 0xff,
            2 => (self.next() as i16) as i32 as u32,
            _ => self.next(),
        }
    }
}

fn main() {
    let trials: u32 = std::env::args()
        .nth(1)
        .and_then(|v| v.parse().ok())
        .unwrap_or(20000);
    let size = 0x1000usize;
    let mut failures = 0;
    for case in CASES {
        let code = assemble(case);
        let steps = case.split("; ").count();
        let mut flash = vec![0u8; size];
        flash[0..4].copy_from_slice(&0x2000_1000u32.to_le_bytes());
        flash[4..8].copy_from_slice(&(FLASH + CODE + 1).to_le_bytes());
        flash[CODE as usize..CODE as usize + code.len()].copy_from_slice(&code);
        let end = CODE as usize + code.len();
        flash[end..end + 2].copy_from_slice(&[0xfe, 0xe7]);
        let mut p = Processor::new();
        p.memory_map(Some(MemoryMapConfig::new(FLASH, 0, size)));
        p.flash_memory(size, &flash);
        p.reset().unwrap();
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15 ^ case.len() as u64);
        let mut shown = 0;
        let mut bad = 0;
        for _ in 0..trials {
            let r = [rng.value(), rng.value(), rng.value(), rng.value()];
            let f = F::of(rng.next() << 28 & 0xf000_0000);
            for (i, reg) in [Reg::R0, Reg::R1, Reg::R2, Reg::R3].into_iter().enumerate() {
                p.set_r(reg, r[i]);
            }
            p.psr.value = f.bits() | (1 << 24);
            p.set_pc(FLASH + CODE);
            for _ in 0..steps {
                p.step();
            }
            let got = [
                p.get_r(Reg::R0),
                p.get_r(Reg::R1),
                p.get_r(Reg::R2),
                p.get_r(Reg::R3),
            ];
            let gf = F::of(p.psr.value);
            let (want, wf) = model(case, r, f);
            if got != want || gf != wf {
                bad += 1;
                if shown < 3 {
                    shown += 1;
                    println!(
                        "  {case}: in {r:08x?} {f:?}\n    got  {got:08x?} {gf:?}\n    want {want:08x?} {wf:?}"
                    );
                }
            }
        }
        if bad > 0 {
            failures += 1;
            println!("FAIL {case}: {bad} of {trials}");
        }
    }
    println!("{} cases, {failures} failing", CASES.len());
    if failures > 0 {
        process::exit(1);
    }
}
