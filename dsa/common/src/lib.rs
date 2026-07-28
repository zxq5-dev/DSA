pub mod asm;
pub mod isa;
pub mod formats;
pub mod process;

pub mod prelude {
    pub use crate::isa::instructions::Instruction;
    pub use crate::isa::register::Register;
}
