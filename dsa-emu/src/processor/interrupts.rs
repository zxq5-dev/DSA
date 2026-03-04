pub enum Interrupt {
    PageFault,
    ProtectionFault,
    Generic(u8),
}
