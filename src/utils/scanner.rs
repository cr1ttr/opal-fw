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

//! A general purpose java-like scanner struct for handling files, or streams
//! 
//! Any type that implements [`Read`] can be used to create a Scanner.
//! 
//! Useful generalized structure for implementing custom 
//! [`crate::asset::Asset`] or [`crate::asset::AssetLoader`] types.

use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::str::Utf8Error;

use thiserror::Error;

macro_rules! impl_read_num {
    ($($t:ty),+) => {
        $(
            paste::paste! {

                #[doc=stringify!(Attempts to read a $t into a buffer and return it.)]
                /// 
                /// This function expects an explicit endian ordering, if you do not care about endianness
                /// you can use [`crate::types::NativeEndian`].
                ///
                /// # Notes
                /// 
                #[doc=concat!("This API does not currently handle the conversion from UTF-8 -> `", stringify!($t), "`.")]
                ///
                /// ```toml
                /// # This will not be parsed to `25_u16`, instead it will become `12_853_u16`.
                /// # The scanner class currently scans bytes, and not text, meaning `25` gets converted to `0x3235`
                /// # And then a u16 would be constructed from the bytes [0x32, 0x35], resulting in 12_853_u16.
                /// age = 25 
                /// ```   
                /// 
                /// # Example 
                /// 
                /// ```
                /// let file = File::new("numbers.csv");
                /// let mut scanner = Scanner::new(file);
                ///
                #[doc=concat!("// Reads a `", stringify!($t), "` in [`crate::types::NativeEndian`] format")]
                #[doc=concat!("let read = scanner.read_", stringify!($t), "::<NativeEndian>()")]
                #[doc=concat!("// Reads a `", stringify!($t), "` in [`crate::types::BigEndian`] format")]
                #[doc=concat!("let read = scanner.read_", stringify!($t), "::<BigEndian>()")]
                #[doc=concat!("// Reads a `", stringify!($t), "` in [`crate::types::LittleEndian`] format")]
                #[doc=concat!("let read = scanner.read_", stringify!($t), "::<LittleEndian>()")]
                /// ```
                /// 
                /// # Errors
                ///
                /// This function tries to read the exact number of bytes, and will return a [`ScannerError`] 
                /// constructed from a [`std::io::ErrorKind::UnexpectedEof`], if the end of the file is reached prematurely.
                pub fn [<read_ $t>]<T: crate::types::ByteOrdering>(&mut self) -> std::io::Result<$t> {
                    let mut buf = [0_u8; std::mem::size_of::<$t>()];
                    self.input.read_exact(&mut buf)?;
                    Ok(T::[<$t _from_bytes>](buf))
                }
            }
        )+
    };
}

/// An error that occurred during scanning.
#[derive(Debug, Error)]
pub enum ScannerError {
    /// An error constructed from an [`std::io::Error`]
    #[error("io error: {0}")]
    IoError(#[from] std::io::Error),

    /// An error constructed from a [`Utf8Error`].
    #[error("utf8 error: {0}")]
    Utf8Error(#[from] Utf8Error)
}

/// A convenience wrapper for scanner results.
pub type Result<T> = std::result::Result<T, ScannerError>;

/// A general purpose scanner struct for scanning and deconstructing binary streams or buffers.
/// 
/// # Note
/// If you are working with text-based formats, you will need to use the 
/// `read_line` and `read_string` methods.
/// The scanner utility does not currently provide a clean way to work with text currently. 
/// 
/// # Examples
/// 
/// ```
/// let csv = File::open("img.png")
/// let mut scanner = Scanner::new(csv);
/// 
/// const PNG_HEADER: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
/// 
/// // Scans and reads bytes into the header buffer.
/// let mut header = [0_u8; 8];
/// scanner.read_bytes(&mut header);
/// 
/// if header == PNG_HEADER {
///     println!("Valid PNG Header!");
/// } else {
///     eprintln!("Not a Valid PNG Header...");
///     return;
/// }
/// 
/// // ...
/// 
/// 
/// ```
pub struct Scanner<R: Read> {
    input: BufReader<R>,
}

impl<R: Read> Scanner<R> {
    /// A scanner constructor.
    /// 
    /// Accepts any type that implements [`Read`].
    /// 
    /// # Examples 
    /// 
    /// ```
    /// // Creates a scanner from a `File`
    /// let file = File::new("config.ini");
    /// let scanner = Scanner::new(file)
    /// 
    /// // Creates a scanner from `Stdin`
    /// let scanner = Scanner::new(std::io::stdin());
    /// ``` 
    pub fn new(input: R) -> Self {
        Self { input: BufReader::new(input) }
    }

    /// Reads an exact number of bytes to fill the supplied buffer.
    /// 
    /// # Errors
    /// 
    /// If EOF is reached before it can fill the buffer this returns an [`std::io::ErrorKind::UnexpectedEof`].
    pub fn read_bytes(&mut self, buf: &mut [u8]) -> Result<()> {
        self.input.read_exact(buf)?;
        Ok(())
    }

    /// Reads from the buffer until a newline character `0xA` is reached.
    ///
    /// # Errors 
    /// 
    /// If the contents are not valid UTF-8, a [`Utf8Error`] will occur.
    pub fn read_line(&mut self) -> Result<String> {
        let mut string = String::new();
        self.input.read_line(&mut string)?;
        Ok(string)
    }

    /// Reads a known-sized string into a buffer and returns it.
    /// 
    /// # Errors
    /// Fails if the string isn't a valid UTF-8 encoded string, returning a [`Utf8Error`] 
    /// 
    /// Tries to read the exact number of bytes, and will return a [`ScannerError`] 
    /// constructed from a [`std::io::ErrorKind::UnexpectedEof`], if the end of the file is reached prematurely.
    pub fn read_string(&mut self, len: usize) -> Result<String> {
        let mut vec = vec![0_u8; len];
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
    /// Moves the internal cursor backwards by N bytes * [`size_of<T>`]
    pub fn back_n_typed<T>(&mut self, offset: usize) -> Result<()> {
        self.input.seek(SeekFrom::Current(-((offset * std::mem::size_of::<T>()) as i64)))?;
        Ok(())
    }

    /// Moves the internal cursor forward by N bytes * [`size_of<T>`]
    pub fn skip_n_typed<T>(&mut self, offset: usize) -> Result<()> {
        self.input.seek(SeekFrom::Current((offset * std::mem::size_of::<T>()) as i64))?;
        Ok(())
    }

    /// Jumps the cursor forward relative to the start by N bytes * [`size_of<T>`]
    pub fn jump_to_typed<T>(&mut self, offset: usize) -> Result<()> {
        self.input.seek(SeekFrom::Start((offset * std::mem::size_of::<T>()) as u64))?;
        Ok(())
    }

    /// Gets the current position in the scanner. 
    /// Useful for debug purposes and error reporting.
    pub fn scanner_pos(&mut self) -> Result<u64> {
        Ok(self.input.stream_position()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_string() {
        let mut scanner = Scanner::new("Hello, World".as_bytes());
        let s = scanner.read_string(5);
        assert!(s.is_ok());
        assert_eq!(s.unwrap(), String::from("Hello"));
    }
}