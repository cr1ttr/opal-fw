/*\==============================================================[-  o  x]===\*/
/*\  OpalFramework - bytes.rs                                                \*/
/*\==========================================================================\*/
/*\                                                                          \*/
/*\  Copyright (c) 2026 Isabelle Hall                                        \*/
/*\                                                                          \*/
/*\  Permission is hereby granted, free of charge, to any person obtaining   \*/
/*\  a copy of this software and associated documentation files (the         \*/
/*\  "Software"), to deal in the Software without restriction, including     \*/
/*\  without limitation the rights to use, copy, modify, merge, publish,     \*/
/*\  distribute, sublicense, and/or sell copies of the Software, and to      \*/
/*\  permit persons to whom the Software is furnished to do so, subject to   \*/
/*\  the following conditions:                                               \*/
/*\                                                                          \*/
/*\  The above copyright notice and this permission notice shall be          \*/
/*\  included in all copies or substantial portions of the Software.         \*/
/*\                                                                          \*/
/*\  THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,         \*/
/*\  EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF      \*/
/*\  MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  \*/
/*\  IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY    \*/
/*\  CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,    \*/
/*\  TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE       \*/
/*\  SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.                  \*/
/*\                                                                          \*/
/*\--------------------------------------------------------------------------\*/

//! A module dedicated to dealing with bytes.

/// A trait that describes converting different numerical types from their byte orderings.
pub trait ByteOrdering {
    // Unsigned Integer Types

    /// Constructs a [`u8`] from bytes using the implemented ordering.
    fn u8_from_bytes(bytes: [u8; std::mem::size_of::<u8>()]) -> u8;
    /// Constructs a [`u16`] from bytes using the implemented ordering.
    fn u16_from_bytes(bytes: [u8; std::mem::size_of::<u16>()]) -> u16;
    /// Constructs a [`u32`] from bytes using the implemented ordering.
    fn u32_from_bytes(bytes: [u8; std::mem::size_of::<u32>()]) -> u32;
    /// Constructs a [`u64`] from bytes using the implemented ordering.
    fn u64_from_bytes(bytes: [u8; std::mem::size_of::<u64>()]) -> u64;
    /// Constructs a [`u128`] from bytes using the implemented ordering.
    fn u128_from_bytes(bytes: [u8; std::mem::size_of::<u128>()]) -> u128;
    
    // Signed Integer Types

    /// Constructs a [`i8`] from bytes using the implemented ordering.
    fn i8_from_bytes(bytes: [u8; std::mem::size_of::<i8>()]) -> i8;
    /// Constructs a [`i16`] from bytes using the implemented ordering.
    fn i16_from_bytes(bytes: [u8; std::mem::size_of::<i16>()]) -> i16;
    /// Constructs a [`i32`] from bytes using the implemented ordering.
    fn i32_from_bytes(bytes: [u8; std::mem::size_of::<i32>()]) -> i32;
    /// Constructs a [`i64`] from bytes using the implemented ordering.
    fn i64_from_bytes(bytes: [u8; std::mem::size_of::<i64>()]) -> i64;
    /// Constructs a [`i128`] from bytes using the implemented ordering.
    fn i128_from_bytes(bytes: [u8; std::mem::size_of::<i128>()]) -> i128;
    
    // Float Types
    // Note: No current plans to support `f16` and `f128`.
    
    /// Constructs a [`f32`] from bytes using the implemented ordering.
    fn f32_from_bytes(bytes: [u8; std::mem::size_of::<f32>()]) -> f32;

    /// Constructs a [`f64`] from bytes using the implemented ordering.
    fn f64_from_bytes(bytes: [u8; std::mem::size_of::<f64>()]) -> f64;
    
    // Pointer Types

    /// Constructs a [`isize`] from bytes using the implemented ordering.    
    fn isize_from_bytes(bytes: [u8; std::mem::size_of::<isize>()]) -> isize;
    
    /// Constructs a [`usize`] from bytes using the implemented ordering.
    fn usize_from_bytes(bytes: [u8; std::mem::size_of::<usize>()]) -> usize;
}

/// A marker struct used for describing and converting bytes to their appropriate types from [`LittleEndian`] ordering.
pub struct LittleEndian;
impl ByteOrdering for LittleEndian {
    fn u8_from_bytes(bytes: [u8; std::mem::size_of::<u8>()]) -> u8 { u8::from_le_bytes(bytes) }
    fn u16_from_bytes(bytes: [u8; std::mem::size_of::<u16>()]) -> u16 { u16::from_le_bytes(bytes) }
    fn u32_from_bytes(bytes: [u8; std::mem::size_of::<u32>()]) -> u32 { u32::from_le_bytes(bytes) }
    fn u64_from_bytes(bytes: [u8; std::mem::size_of::<u64>()]) -> u64 { u64::from_le_bytes(bytes) }
    fn u128_from_bytes(bytes: [u8; std::mem::size_of::<u128>()]) -> u128 { u128::from_le_bytes(bytes) }
    fn i8_from_bytes(bytes: [u8; std::mem::size_of::<i8>()]) -> i8 { i8::from_le_bytes(bytes) }
    fn i16_from_bytes(bytes: [u8; std::mem::size_of::<i16>()]) -> i16 { i16::from_le_bytes(bytes) }
    fn i32_from_bytes(bytes: [u8; std::mem::size_of::<i32>()]) -> i32 { i32::from_le_bytes(bytes) }
    fn i64_from_bytes(bytes: [u8; std::mem::size_of::<i64>()]) -> i64 { i64::from_le_bytes(bytes) }
    fn i128_from_bytes(bytes: [u8; std::mem::size_of::<i128>()]) -> i128 { i128::from_le_bytes(bytes) }
    fn f32_from_bytes(bytes: [u8; std::mem::size_of::<f32>()]) -> f32 { f32::from_le_bytes(bytes) }
    fn f64_from_bytes(bytes: [u8; std::mem::size_of::<f64>()]) -> f64 { f64::from_le_bytes(bytes) }
    fn isize_from_bytes(bytes: [u8; std::mem::size_of::<isize>()]) -> isize { isize::from_le_bytes(bytes) }
    fn usize_from_bytes(bytes: [u8; std::mem::size_of::<usize>()]) -> usize { usize::from_le_bytes(bytes) }
}

/// A marker struct used for describing and converting bytes to their appropriate types from [`BigEndian`] ordering.
pub struct BigEndian;

impl ByteOrdering for BigEndian {
    fn u8_from_bytes(bytes: [u8; std::mem::size_of::<u8>()]) -> u8 { u8::from_be_bytes(bytes) }
    fn u16_from_bytes(bytes: [u8; std::mem::size_of::<u16>()]) -> u16 { u16::from_be_bytes(bytes) }
    fn u32_from_bytes(bytes: [u8; std::mem::size_of::<u32>()]) -> u32 { u32::from_be_bytes(bytes) }
    fn u64_from_bytes(bytes: [u8; std::mem::size_of::<u64>()]) -> u64 { u64::from_be_bytes(bytes) }
    fn u128_from_bytes(bytes: [u8; std::mem::size_of::<u128>()]) -> u128 { u128::from_be_bytes(bytes) }
    fn i8_from_bytes(bytes: [u8; std::mem::size_of::<i8>()]) -> i8 { i8::from_be_bytes(bytes) }
    fn i16_from_bytes(bytes: [u8; std::mem::size_of::<i16>()]) -> i16 { i16::from_be_bytes(bytes) }
    fn i32_from_bytes(bytes: [u8; std::mem::size_of::<i32>()]) -> i32 { i32::from_be_bytes(bytes) }
    fn i64_from_bytes(bytes: [u8; std::mem::size_of::<i64>()]) -> i64 { i64::from_be_bytes(bytes) }
    fn i128_from_bytes(bytes: [u8; std::mem::size_of::<i128>()]) -> i128 { i128::from_be_bytes(bytes) }
    fn f32_from_bytes(bytes: [u8; std::mem::size_of::<f32>()]) -> f32 { f32::from_be_bytes(bytes) }
    fn f64_from_bytes(bytes: [u8; std::mem::size_of::<f64>()]) -> f64 { f64::from_be_bytes(bytes) }
    fn isize_from_bytes(bytes: [u8; std::mem::size_of::<isize>()]) -> isize { isize::from_be_bytes(bytes) }
    fn usize_from_bytes(bytes: [u8; std::mem::size_of::<usize>()]) -> usize { usize::from_be_bytes(bytes) }
}

/// A marker struct used for describing and converting bytes to their appropriate types from [`NativeEndian`] ordering.
pub struct NativeEndian;
impl ByteOrdering for NativeEndian {
    fn u8_from_bytes(bytes: [u8; std::mem::size_of::<u8>()]) -> u8 { u8::from_ne_bytes(bytes) }
    fn u16_from_bytes(bytes: [u8; std::mem::size_of::<u16>()]) -> u16 { u16::from_ne_bytes(bytes) }
    fn u32_from_bytes(bytes: [u8; std::mem::size_of::<u32>()]) -> u32 { u32::from_ne_bytes(bytes) }
    fn u64_from_bytes(bytes: [u8; std::mem::size_of::<u64>()]) -> u64 { u64::from_ne_bytes(bytes) }
    fn u128_from_bytes(bytes: [u8; std::mem::size_of::<u128>()]) -> u128 { u128::from_ne_bytes(bytes) }
    fn i8_from_bytes(bytes: [u8; std::mem::size_of::<i8>()]) -> i8 { i8::from_ne_bytes(bytes) }
    fn i16_from_bytes(bytes: [u8; std::mem::size_of::<i16>()]) -> i16 { i16::from_ne_bytes(bytes) }
    fn i32_from_bytes(bytes: [u8; std::mem::size_of::<i32>()]) -> i32 { i32::from_ne_bytes(bytes) }
    fn i64_from_bytes(bytes: [u8; std::mem::size_of::<i64>()]) -> i64 { i64::from_ne_bytes(bytes) }
    fn i128_from_bytes(bytes: [u8; std::mem::size_of::<i128>()]) -> i128 { i128::from_ne_bytes(bytes) }
    fn f32_from_bytes(bytes: [u8; std::mem::size_of::<f32>()]) -> f32 { f32::from_ne_bytes(bytes) }
    fn f64_from_bytes(bytes: [u8; std::mem::size_of::<f64>()]) -> f64 { f64::from_ne_bytes(bytes) }
    fn isize_from_bytes(bytes: [u8; std::mem::size_of::<isize>()]) -> isize { isize::from_ne_bytes(bytes) }
    fn usize_from_bytes(bytes: [u8; std::mem::size_of::<usize>()]) -> usize { usize::from_ne_bytes(bytes) }
}