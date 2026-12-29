/*\==============================================================[-  o  x]===\*/
/*\  OpalFramework - asset.rs                                                \*/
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

//! A module for facilitating the loading, saving, and creation of [`Asset`]s.
//! 
//! Opal considers files that can be loaded or saved from memory as an [`Asset`].
//! 
//! # Examples
//! 
//! A non-comprehensive list of [`Asset`] types:
//! 
//! - Audio Sources
//! - Meshes
//! - Textures
//! - Fonts
//! - Configuration Files
//! 
//! # Note 
//! 
//! Opal's asset support currently is quite poor.
//! 
//! It's recommended you implement [`AssetLoader`] and [`Asset`] for any supporting [`Asset`] types you may currently need.

pub mod font;

/// A trait for implementing your own asset loader.
/// 
/// Useful for extending holes in the API.
/// 
/// This trait, in combination with the [`Asset`] marker trait will give you an escape hatch to use `Opal` in the way that *you* want.
/// As well as, ways that I simply haven't gotten to yet.
pub trait AssetLoader {
    /// An associated type that describes the resulting output, this should be your consuming [`Asset`] type.
    type Output;
    /// An associated error type, if you do not want to implement an error you can simply implement this using a unit type like so: 
    /// `type Error = ();`
    type Error;

    /// The primary way to load an asset.
    /// 
    /// Accepts any type that can be used as a [`str`] reference, this makes the API surface a lot smoother.
    /// To actually make use of `path`, you should do `let path = path.as_ref();` at the start of this function. 
    /// 
    /// On success this returns [`Self::Output`], on failure, [`Self::Error`].
    fn load(&mut self, path: impl AsRef<str>) -> Result<Self::Output, Self::Error>; 
}

/// A simple marker trait that signifies that a type is to be treated as an Opal [`Asset`]
/// 
/// # Note
/// 
/// It may be necessary to introduce custom assets into `Opal`
/// 
/// It's important that any custom types that would like to be registered as Asset implement this trait,
/// otherwise they will not be fully usable.
/// 
/// # Examples 
/// ```
/// // A custom asset for '.bsp' files.
/// pub struct Bsp {
///     // ...
/// }
/// 
/// impl Asset for Bsp {}
/// ```
pub trait Asset {}