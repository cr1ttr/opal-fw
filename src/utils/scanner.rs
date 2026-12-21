/*\==============================================================[-  o  x]===\*/
/*\  OpalFramework - scanner.rs                                              \*/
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

use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::str::Utf8Error;

use thiserror::Error;

macro_rules! impl_read_num {
    ($($t:ty),+) => {
        $(
            paste::paste! {
                pub fn [<read_ $t>]<T: crate::types::ByteOrdering>(&mut self) -> std::io::Result<$t> {
                    let mut buf = [0_u8; std::mem::size_of::<$t>()];
                    self.input.read_exact(&mut buf)?;
                    Ok(T::[<$t _from_bytes>](buf))
                }
            }
        )+
    };
}

#[derive(Debug, Error)]
pub enum ScannerError {
    #[error("io error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("utf8 error: {0}")]
    Utf8Error(#[from] Utf8Error)
}

pub type Result<T> = std::result::Result<T, ScannerError>;

pub struct Scanner<R: Read> {
    input: BufReader<R>,
}

impl<R: Read> Scanner<R> {
    pub fn new(input: R) -> Self {
        Self { input: BufReader::new(input) }
    }

    pub fn read_line(&mut self) -> Result<String> {
        let mut string = String::new();
        self.input.read_line(&mut string)?;
        Ok(string)
    }

    pub fn read_string(&mut self, len: usize) -> Result<String> {
        let mut vec = Vec::<u8>::with_capacity(len);
        let mut buf = vec.as_mut_slice();
        self.input.read_exact(&mut buf)?;
        let string = str::from_utf8(buf)?.to_string();
        Ok(string)
    }

    impl_read_num! {
        u8, u16, u32, u64, u128, 
        i8, i16, i32, i64, i128,
        f32, f64,
        isize, usize
    }
}

impl<R: Read + Seek> Scanner<R> {
    /// Moves the internal cursor backwards by N bytes * size_of<T>
    pub fn back_n_typed<T>(&mut self, offset: usize) -> Result<()> {
        self.input.seek(SeekFrom::Current((offset * std::mem::size_of::<T>()) as i64))?;
        Ok(())
    }

    /// Moves the internal cursor forward by N bytes * size_of<T>
    pub fn skip_n_typed<T>(&mut self, offset: usize) -> Result<()> {
        self.input.seek(SeekFrom::Current(-((offset * std::mem::size_of::<T>()) as i64)))?;
        Ok(())
    }

    /// Jumps the cursor forward relative to the start by N bytes * size_of<T>
    pub fn jump_to_typed<T>(&mut self, offset: usize) -> Result<()> {
        self.input.seek(SeekFrom::Start((offset * std::mem::size_of::<T>()) as u64))?;
        Ok(())
    }
}

