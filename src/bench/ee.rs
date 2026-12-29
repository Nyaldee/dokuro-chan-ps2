//! Le processeur de la PS2 (Emotion Engine, R5900), juste assez pour exécuter
//! des fonctions du jeu : les entiers sur 64 bits, les flottants, les
//! chargements de 128 bits. Ni VU, ni instructions multimédias, ni matériel :
//! une instruction inconnue arrête l'essai.

/// L'adresse de retour d'un appel venu du banc.
const STOP: u32 = 0;
/// La mémoire de la PS2, 32 Mo.
const MEMORY: usize = 32 << 20;

pub struct Ee {
    pub mem: Vec<u8>,
    pub r: [u64; 32],
    /// La moitié haute des registres (lq, sq).
    high: [u64; 32],
    pub f: [f32; 32],
    hi: [u64; 2],
    lo: [u64; 2],
    acc: f32,
    cond: bool,
    pub pc: u32,
}

/// Ce que fait une instruction de la suite du programme.
enum Flow {
    Next,
    /// Saut après l'instruction suivante.
    Jump(u32),
    /// Saut non pris d'un branchement « likely » : l'instruction suivante est
    /// sautée.
    Skip,
}

impl Ee {
    /// L'exécutable (ELF) chargé en mémoire.
    pub fn new(elf: &[u8], gp: u32) -> Ee {
        let word = |at: usize| u32::from_le_bytes(elf[at..at + 4].try_into().unwrap()) as usize;
        let mut mem = vec![0; MEMORY];
        for k in 0..usize::from(elf[44]) {
            let at = word(28) + 32 * k;
            let (offset, address, size) = (word(at + 4), word(at + 8), word(at + 16));
            mem[address..address + size].copy_from_slice(&elf[offset..offset + size]);
        }
        let mut ee = Ee { mem, r: [0; 32], high: [0; 32], f: [0.0; 32], hi: [0; 2], lo: [0; 2], acc: 0.0, cond: false, pc: STOP };
        ee.r[28] = u64::from(gp);
        ee.r[29] = MEMORY as u64 - 0x100;
        ee
    }

    pub fn stopped(&self) -> bool {
        self.pc == STOP
    }

    /// Prépare l'appel d'une fonction ; [`Ee::step`] l'exécute.
    pub fn enter(&mut self, address: u32, args: &[i32]) {
        for (k, &v) in args.iter().enumerate() {
            self.r[4 + k] = i64::from(v) as u64;
        }
        self.r[31] = u64::from(STOP);
        self.pc = address;
    }

    /// Revient de la fonction où l'on vient d'entrer, avec ce résultat.
    pub fn leave(&mut self, result: i32) {
        self.r[2] = i64::from(result) as u64;
        self.pc = self.r[31] as u32;
    }

    pub fn arg(&self, k: usize) -> i32 {
        self.r[4 + k] as i32
    }

    fn bytes<const N: usize>(&self, at: u32) -> [u8; N] {
        let at = at as usize & (MEMORY - 1);
        self.mem[at..at + N].try_into().unwrap()
    }

    fn put(&mut self, at: u32, bytes: &[u8]) {
        let at = at as usize & (MEMORY - 1);
        self.mem[at..at + bytes.len()].copy_from_slice(bytes);
    }

    pub fn u8(&self, at: u32) -> u8 {
        self.bytes::<1>(at)[0]
    }

    pub fn u32(&self, at: u32) -> u32 {
        u32::from_le_bytes(self.bytes(at))
    }

    pub fn set_u8(&mut self, at: u32, v: u8) {
        self.put(at, &[v]);
    }

    pub fn set_u16(&mut self, at: u32, v: u16) {
        self.put(at, &v.to_le_bytes());
    }

    /// Une chaîne terminée par 0.
    pub fn text(&self, at: u32) -> String {
        String::from_utf8_lossy(&(at..).map(|a| self.u8(a)).take_while(|&c| c != 0).collect::<Vec<_>>()).into_owned()
    }

    pub fn set_text(&mut self, at: u32, text: &str) {
        self.put(at, text.as_bytes());
        self.set_u8(at + text.len() as u32, 0);
    }

    /// Le résultat d'un calcul flottant (fait en double précision, donc
    /// exact ou presque), arrondi comme demandé ; l'EE n'a pas de nombres
    /// dénormalisés.
    /// Un résultat en simple précision, arrondi au plus proche comme sur PC (la
    /// console arrondit vers zéro) ; pas de nombres dénormalisés.
    fn round(v: f64) -> f32 {
        let out = v as f32;
        if out.is_subnormal() { 0.0 } else { out }
    }

    fn set(&mut self, k: usize, v: u64) {
        if k != 0 {
            self.r[k] = v;
        }
    }

    /// Une instruction, et la suivante si c'est un saut ; vrai si le programme
    /// a sauté.
    pub fn step(&mut self) -> bool {
        let pc = self.pc;
        match self.execute(self.u32(pc), pc) {
            Flow::Next => self.pc = pc + 4,
            Flow::Skip => self.pc = pc + 8,
            Flow::Jump(to) => {
                let delay = self.execute(self.u32(pc + 4), pc + 4);
                assert!(matches!(delay, Flow::Next), "saut dans un saut à {pc:08x}");
                self.pc = to;
                return true;
            }
        }
        false
    }

    fn execute(&mut self, i: u32, pc: u32) -> Flow {
        let (rs, rt, rd, sa) = ((i >> 21 & 31) as usize, (i >> 16 & 31) as usize, (i >> 11 & 31) as usize, i >> 6 & 31);
        let (a, b) = (self.r[rs], self.r[rt]);
        let imm = i64::from(i as i16);
        let at = (a as u32).wrapping_add(imm as u32);
        let target = pc.wrapping_add(4).wrapping_add((imm as u32) << 2);
        let word = |v: u32| i64::from(v as i32) as u64;
        let branch = |taken: bool, likely: bool| match (taken, likely) {
            (true, _) => Flow::Jump(target),
            (false, true) => Flow::Skip,
            _ => Flow::Next,
        };
        match i >> 26 {
            0 => match i & 63 {
                0 => self.set(rd, word((b as u32) << sa)),
                2 => self.set(rd, word(b as u32 >> sa)),
                3 => self.set(rd, word((b as i32 >> sa) as u32)),
                4 => self.set(rd, word((b as u32) << (a & 31))),
                6 => self.set(rd, word(b as u32 >> (a & 31))),
                7 => self.set(rd, word((b as i32 >> (a & 31)) as u32)),
                8 => return Flow::Jump(a as u32),
                9 => {
                    self.set(rd, u64::from(pc + 8));
                    return Flow::Jump(a as u32);
                }
                10 if b == 0 => self.set(rd, a),
                11 if b != 0 => self.set(rd, a),
                10 | 11 | 15 => {}
                16 => self.set(rd, self.hi[0]),
                17 => self.hi[0] = a,
                18 => self.set(rd, self.lo[0]),
                19 => self.lo[0] = a,
                20 => self.set(rd, b << (a & 63)),
                22 => self.set(rd, b >> (a & 63)),
                23 => self.set(rd, (b as i64 >> (a & 63)) as u64),
                24 => self.mult(0, rd, i64::from(a as i32) * i64::from(b as i32)),
                25 => self.mult(0, rd, (u64::from(a as u32) * u64::from(b as u32)) as i64),
                26 => self.div(0, a, b),
                27 => self.divu(0, a, b),
                32 | 33 => self.set(rd, word((a as u32).wrapping_add(b as u32))),
                34 | 35 => self.set(rd, word((a as u32).wrapping_sub(b as u32))),
                36 => self.set(rd, a & b),
                37 => self.set(rd, a | b),
                38 => self.set(rd, a ^ b),
                39 => self.set(rd, !(a | b)),
                42 => self.set(rd, u64::from((a as i64) < b as i64)),
                43 => self.set(rd, u64::from(a < b)),
                44 | 45 => self.set(rd, a.wrapping_add(b)),
                46 | 47 => self.set(rd, a.wrapping_sub(b)),
                56 => self.set(rd, b << sa),
                58 => self.set(rd, b >> sa),
                59 => self.set(rd, (b as i64 >> sa) as u64),
                60 => self.set(rd, b << (sa + 32)),
                62 => self.set(rd, b >> (sa + 32)),
                63 => self.set(rd, (b as i64 >> (sa + 32)) as u64),
                _ => self.unknown(i, pc),
            },
            1 => match rt {
                0 | 2 => return branch((a as i64) < 0, rt == 2),
                1 | 3 => return branch(a as i64 >= 0, rt == 3),
                _ => self.unknown(i, pc),
            },
            2 => return Flow::Jump((i & 0x3FF_FFFF) << 2),
            3 => {
                self.r[31] = u64::from(pc + 8);
                return Flow::Jump((i & 0x3FF_FFFF) << 2);
            }
            4 | 20 => return branch(a == b, i >> 26 == 20),
            5 | 21 => return branch(a != b, i >> 26 == 21),
            6 | 22 => return branch(a as i64 <= 0, i >> 26 == 22),
            7 | 23 => return branch(a as i64 > 0, i >> 26 == 23),
            8 | 9 => self.set(rt, word((a as u32).wrapping_add(imm as u32))),
            10 => self.set(rt, u64::from((a as i64) < imm)),
            11 => self.set(rt, u64::from(a < imm as u64)),
            12 => self.set(rt, a & u64::from(i & 0xFFFF)),
            13 => self.set(rt, a | u64::from(i & 0xFFFF)),
            14 => self.set(rt, a ^ u64::from(i & 0xFFFF)),
            15 => self.set(rt, word(i << 16)),
            17 => return self.float(i, pc, branch),
            24 | 25 => self.set(rt, a.wrapping_add(imm as u64)),
            28 => match i & 63 {
                16 => self.set(rd, self.hi[1]),
                18 => self.set(rd, self.lo[1]),
                24 => self.mult(1, rd, i64::from(a as i32) * i64::from(b as i32)),
                26 => self.div(1, a, b),
                27 => self.divu(1, a, b),
                // pcpyld : deux moitiés basses réunies.
                9 if sa == 14 => {
                    self.set(rd, b);
                    self.high[rd] = a;
                }
                _ => self.unknown(i, pc),
            },
            30 => {
                let v: [u8; 16] = self.bytes(at & !15);
                self.set(rt, u64::from_le_bytes(v[..8].try_into().unwrap()));
                self.high[rt] = u64::from_le_bytes(v[8..].try_into().unwrap());
            }
            31 => {
                self.put(at & !15, &b.to_le_bytes());
                self.put((at & !15) + 8, &self.high[rt].to_le_bytes());
            }
            32 => self.set(rt, i64::from(self.u8(at) as i8) as u64),
            33 => self.set(rt, i64::from(i16::from_le_bytes(self.bytes(at))) as u64),
            35 => self.set(rt, word(self.u32(at))),
            36 => self.set(rt, u64::from(self.u8(at))),
            37 => self.set(rt, u64::from(u16::from_le_bytes(self.bytes(at)))),
            39 => self.set(rt, u64::from(self.u32(at))),
            55 => self.set(rt, u64::from_le_bytes(self.bytes(at))),
            40 => self.put(at, &[b as u8]),
            41 => self.put(at, &(b as u16).to_le_bytes()),
            43 => self.put(at, &(b as u32).to_le_bytes()),
            63 => self.put(at, &b.to_le_bytes()),
            49 => self.f[rt] = f32::from_bits(self.u32(at)),
            57 => self.put(at, &self.f[rt].to_bits().to_le_bytes()),
            // Accès non alignés (copies de structures) : ldl, ldr, sdl, sdr,
            // lwl, lwr, swl, swr.
            26 | 27 | 34 | 38 | 42 | 44 | 45 | 46 => self.unaligned(i >> 26, rt, at),
            51 => {}
            _ => self.unknown(i, pc),
        }
        Flow::Next
    }

    fn mult(&mut self, unit: usize, rd: usize, v: i64) {
        self.lo[unit] = i64::from(v as i32) as u64;
        self.hi[unit] = i64::from((v >> 32) as i32) as u64;
        self.set(rd, self.lo[unit]);
    }

    fn div(&mut self, unit: usize, a: u64, b: u64) {
        let (a, b) = (a as i32, b as i32);
        let (q, r) = if b == 0 { (if a < 0 { 1 } else { -1 }, a) } else { (a.wrapping_div(b), a.wrapping_rem(b)) };
        self.lo[unit] = i64::from(q) as u64;
        self.hi[unit] = i64::from(r) as u64;
    }

    fn divu(&mut self, unit: usize, a: u64, b: u64) {
        let (a, b) = (a as u32, b as u32);
        let (q, r) = (a.checked_div(b).unwrap_or(u32::MAX), a.checked_rem(b).unwrap_or(a));
        self.lo[unit] = i64::from(q as i32) as u64;
        self.hi[unit] = i64::from(r as i32) as u64;
    }

    /// Une moitié d'un accès non aligné de 4 ou 8 octets : « left » couvre
    /// jusqu'à `at`, « right » depuis `at`.
    fn unaligned(&mut self, op: u32, rt: usize, at: u32) {
        let (size, left, store) = match op {
            26 => (8, true, false),
            27 => (8, false, false),
            34 => (4, true, false),
            38 => (4, false, false),
            42 => (4, true, true),
            46 => (4, false, true),
            44 => (8, true, true),
            _ => (8, false, true),
        };
        let base = at & !(size - 1);
        let k = at - base;
        // Octet de la mémoire, octet du registre.
        let pairs: Vec<(u32, u32)> = if left { (0..=k).map(|m| (m, m + size - 1 - k)).collect() } else { (k..size).map(|m| (m, m - k)).collect() };
        let mut v = self.r[rt].to_le_bytes();
        for (m, r) in pairs {
            if store {
                self.set_u8(base + m, v[r as usize]);
            } else {
                v[r as usize] = self.u8(base + m);
            }
        }
        if !store {
            let v = u64::from_le_bytes(v);
            self.set(rt, if size == 4 { i64::from(v as i32) as u64 } else { v });
        }
    }

    fn float(&mut self, i: u32, pc: u32, branch: impl Fn(bool, bool) -> Flow) -> Flow {
        let (ft, fs, fd) = ((i >> 16 & 31) as usize, (i >> 11 & 31) as usize, (i >> 6 & 31) as usize);
        match i >> 21 & 31 {
            0 => self.set(ft, i64::from(self.f[fs].to_bits() as i32) as u64),
            4 => self.f[fs] = f32::from_bits(self.r[ft] as u32),
            2 | 6 => {}
            8 => return branch(self.cond == (ft & 1 == 1), ft & 2 != 0),
            20 if i & 63 == 32 => self.f[fd] = Ee::round(f64::from(self.f[fs].to_bits() as i32)),
            16 => {
                let (a, b, acc) = (f64::from(self.f[fs]), f64::from(self.f[ft]), f64::from(self.acc));
                let product = f64::from(Ee::round(a * b));
                match i & 63 {
                    0 => self.f[fd] = Ee::round(a + b),
                    1 => self.f[fd] = Ee::round(a - b),
                    2 => self.f[fd] = Ee::round(a * b),
                    3 => self.f[fd] = if b == 0.0 { f32::MAX.copysign((a * b.signum()) as f32) } else { Ee::round(a / b) },
                    4 => self.f[fd] = Ee::round(b.abs().sqrt()),
                    5 => self.f[fd] = self.f[fs].abs(),
                    6 => self.f[fd] = self.f[fs],
                    7 => self.f[fd] = -self.f[fs],
                    24 => self.acc = Ee::round(a + b),
                    25 => self.acc = Ee::round(a - b),
                    26 => self.acc = Ee::round(a * b),
                    28 => self.f[fd] = Ee::round(acc + product),
                    29 => self.f[fd] = Ee::round(acc - product),
                    30 => self.acc = Ee::round(acc + product),
                    31 => self.acc = Ee::round(acc - product),
                    // cvt.w.s tronque toujours.
                    36 => self.f[fd] = f32::from_bits(self.f[fs] as i32 as u32),
                    40 => self.f[fd] = self.f[fs].max(self.f[ft]),
                    41 => self.f[fd] = self.f[fs].min(self.f[ft]),
                    48 => self.cond = false,
                    50 => self.cond = a == b,
                    52 => self.cond = a < b,
                    54 => self.cond = a <= b,
                    _ => self.unknown(i, pc),
                }
            }
            _ => self.unknown(i, pc),
        }
        Flow::Next
    }

    fn unknown(&self, i: u32, pc: u32) {
        panic!("instruction {i:08x} inconnue à {pc:08x}");
    }
}
