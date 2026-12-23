/*\==============================================================[-  o  x]===\*/
/*\  OpalFramework - ttf.rs                                                  \*/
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

//! A module for loading and handling the [`TrueType`](https://en.wikipedia.org/wiki/TrueType) file format.
//!
//! # Note
//! Opal implements it's own loading for this file, not because another library couldn't do it better, but because I wanted
//! to explore font-rendering.
//! 
//! If you want something that is more efficient, opal does not support other backends directly, but you can `BYOC` (Bring Your Own Crate).
//! [`crate::asset::Asset`] and [`crate::asset::AssetLoader`] but give you the escape hatch needed to load your own assets.

// ignore this for now.
#![allow(unused)]

use std::fs::File;

use thiserror::Error;

use crate::{asset::{Asset, AssetLoader, font::Font}, utils::scanner::{Scanner, ScannerError}};

/// The structure for defining a TrueType font file.
pub struct Ttf {

}

impl Asset for Ttf {}
impl Font for Ttf {}

/// An error that occurred while loading the TrueType font file format.
#[derive(Debug, Error)]
pub enum TtfLoadError {
    /// An error constructed from [`ScannerError`].
    #[error("scanner error: {0}")]
    ScannerError(#[from] ScannerError),

    /// An error constructed from [`std::io::Error`].
    #[error("io error: {0}")]
    IoError(#[from] std::io::Error)
}

impl AssetLoader for Ttf {
    type Output = Self;
    type Error = TtfLoadError;

    fn load(path: impl AsRef<str>) -> Result<Self::Output, Self::Error> {
        let path = path.as_ref();
        let file = File::open(path)?;
        let scanner = Scanner::new(file);

        let mut ttf = Ttf {};

        Ok(ttf)
    }
}

