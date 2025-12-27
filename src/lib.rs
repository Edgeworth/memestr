#![warn(
    clippy::all,
    clippy::pedantic,
    future_incompatible,
    macro_use_extern_crate,
    meta_variable_misuse,
    missing_abi,
    nonstandard_style,
    noop_method_call,
    rust_2018_compatibility,
    rust_2018_idioms,
    rust_2021_compatibility,
    trivial_casts,
    unreachable_pub,
    unsafe_code,
    unsafe_op_in_unsafe_fn,
    unused_import_braces,
    unused_lifetimes,
    unused_qualifications,
    unused
)]
#![allow(
    clippy::cast_lossless,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::items_after_statements,
    clippy::many_single_char_names,
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    clippy::module_name_repetitions,
    clippy::similar_names,
    clippy::struct_excessive_bools,
    clippy::too_many_lines,
    clippy::unreadable_literal
)]

pub mod strn;

pub use strn::{StrN, StrNError};

pub type Result<T> = std::result::Result<T, StrNError>;

pub const fn s<const N: usize>(literal: &'static str) -> StrN<N> {
    match StrN::<N>::from_literal(literal) {
        Ok(strn) => strn,
        Err(_) => panic!("invalid literal"),
    }
}

macro_rules! define_s_fns {
    ($($name:ident => $n:literal),* $(,)?) => {
        $(
            pub const fn $name(literal: &'static str) -> StrN<$n> {
                s::<$n>(literal)
            }
        )*
    };
}

define_s_fns! {
    s1 => 1,
    s2 => 2,
    s3 => 3,
    s4 => 4,
    s5 => 5,
    s6 => 6,
    s7 => 7,
    s8 => 8,
    s9 => 9,
    s10 => 10,
    s11 => 11,
    s12 => 12,
    s13 => 13,
    s14 => 14,
    s15 => 15,
    s16 => 16,
    s17 => 17,
    s18 => 18,
    s19 => 19,
    s20 => 20,
    s21 => 21,
    s22 => 22,
    s23 => 23,
    s24 => 24,
    s25 => 25,
    s26 => 26,
    s27 => 27,
    s28 => 28,
    s29 => 29,
    s30 => 30,
    s31 => 31,
    s32 => 32,
}
