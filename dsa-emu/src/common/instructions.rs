#[derive(Clone, Copy)]
pub struct InstructionWord(pub u32);

impl InstructionWord {
    #[inline]
    pub fn opcode(self) -> u8 {
        ((self.0 >> 26) & 0x3F) as u8
    }

    // Src shared between R type and I type
    #[inline]
    pub fn src1(self) -> Reg {
        Reg::from_u8_unchecked(((self.0 >> 21) & 0x1F) as u8)
    }

    // Dest shared between R type and I type
    #[inline]
    pub fn dest(self) -> Reg {
        Reg::from_u8_unchecked(((self.0 >> 16) & 0x1F) as u8)
    }

    // Secondary Src for R type only
    #[inline]
    pub fn src2(self) -> Reg {
        Reg::from_u8_unchecked(((self.0 >> 11) & 0x1F) as u8)
    }

    // Misc/Conditional reg for R type only
    #[inline]
    pub fn misc(self) -> Reg {
        Reg::from_u8_unchecked(((self.0 >> 6) & 0x1F) as u8)
    }

    // Shift amount / misc data for R type only
    #[inline]
    pub fn shamt(self) -> u8 {
        (self.0 & 0x3F) as u8
    }

    // 16 Bit immediate for I type only
    #[inline]
    pub fn imm16(self) -> u16 {
        self.0 as u16
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opcode {
    Nop = 0,

    // move
    Mov = 1,
    CMov = 2,

    // load
    Ldb = 3,
    Ldbs = 4,
    Ldh = 5,
    Ldhs = 6,
    Ldw = 7,

    // store
    Stb = 8,
    Sth = 9,
    Stw = 10,

    // load immediate
    Lli = 11,
    Lui = 12,

    // comparison
    Ieq = 13,
    Ine = 14,
    Ilt = 15,
    Ile = 16,
    Igt = 17,
    Ige = 18,

    // jump
    Jmp = 19,
    Jez = 20,
    Jnz = 21,
    Jic = 22,
    Jnc = 23,

    // bitwise
    And = 24,
    Nand = 25,
    Or = 26,
    Nor = 27,
    Xor = 28,
    Xnor = 29,
    Not = 30,

    // arithmetic
    Add = 31,
    Sub = 32,
    Shl = 33,
    Shr = 34,
    Addi = 35,
    Subi = 36,

    // system
    Int = 37,
    Hlt = 38,
}

impl Opcode {
    #[inline]
    pub fn from_u8(val: u8) -> Option<Self> {
        if val <= Self::Hlt as u8 {
            Some(unsafe { std::mem::transmute(val) })
        } else {
            None
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
#[non_exhaustive]
pub enum Reg {
    // general purpose
    Rg0 = 0,
    Rg1 = 1,
    Rg2 = 2,
    Rg3 = 3,
    Rg4 = 4,
    Rg5 = 5,
    Rg6 = 6,
    Rg7 = 7,
    Rg8 = 8,
    Rg9 = 9,
    Rga = 10,
    Rgb = 11,
    Rgc = 12,
    Rgd = 13,
    Rge = 14,
    Rgf = 15,

    // special purpose
    Zero = 16,
    Acc = 17,
    Spr = 18,
    Bpr = 19,
    Ret = 20,
    Idr = 21,
    Mmr = 22,

    // system - read only
    Mar = 23,
    Mdr = 24,
    Sts = 25,
    Cir = 26,
    Pcx = 27,

    #[default]
    Null = 28,
}

impl Reg {
    #[must_use]
    #[inline]
    pub fn from_u8_unchecked(idx: u8) -> Self {
        debug_assert!(idx <= 28);
        unsafe { std::mem::transmute(idx) }
    }

    #[inline]
    pub fn from_u8(idx: u8) -> Result<Self, ()> {
        if idx > 28 {
            return Err(());
        }
        Ok(Self::from_u8_unchecked(idx))
    }
}
