//! 클래스·필드·메서드의 접근 플래그.

pub const PUBLIC: u32 = 0x1;
pub const PRIVATE: u32 = 0x2;
pub const PROTECTED: u32 = 0x4;
pub const STATIC: u32 = 0x8;
pub const FINAL: u32 = 0x10;
pub const SYNCHRONIZED: u32 = 0x20;
/// 필드에서는 volatile, 메서드에서는 bridge.
pub const VOLATILE_OR_BRIDGE: u32 = 0x40;
/// 필드에서는 transient, 메서드에서는 varargs.
pub const TRANSIENT_OR_VARARGS: u32 = 0x80;
pub const NATIVE: u32 = 0x100;
pub const INTERFACE: u32 = 0x200;
pub const ABSTRACT: u32 = 0x400;
pub const STRICT: u32 = 0x800;
pub const SYNTHETIC: u32 = 0x1000;
pub const ANNOTATION: u32 = 0x2000;
pub const ENUM: u32 = 0x4000;
pub const CONSTRUCTOR: u32 = 0x10000;
pub const DECLARED_SYNCHRONIZED: u32 = 0x20000;

/// 플래그가 어디에 붙은 것인지. 같은 비트가 자리에 따라 뜻이 다르다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Class,
    Field,
    Method,
}

/// 플래그를 `public static final`처럼 읽을 수 있게 적는다.
pub fn describe(flags: u32, kind: Kind) -> String {
    let names: [(u32, &str); 17] = [
        (PUBLIC, "public"),
        (PRIVATE, "private"),
        (PROTECTED, "protected"),
        (STATIC, "static"),
        (FINAL, "final"),
        (SYNCHRONIZED, "synchronized"),
        (
            VOLATILE_OR_BRIDGE,
            if kind == Kind::Field {
                "volatile"
            } else {
                "bridge"
            },
        ),
        (
            TRANSIENT_OR_VARARGS,
            if kind == Kind::Field {
                "transient"
            } else {
                "varargs"
            },
        ),
        (NATIVE, "native"),
        (INTERFACE, "interface"),
        (ABSTRACT, "abstract"),
        (STRICT, "strictfp"),
        (SYNTHETIC, "synthetic"),
        (ANNOTATION, "annotation"),
        (ENUM, "enum"),
        (CONSTRUCTOR, "constructor"),
        (DECLARED_SYNCHRONIZED, "declared-synchronized"),
    ];
    names
        .iter()
        .filter(|(bit, _)| flags & bit != 0)
        .map(|(_, name)| *name)
        .collect::<Vec<_>>()
        .join(" ")
}
