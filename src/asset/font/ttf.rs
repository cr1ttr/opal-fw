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

use std::{collections::{HashMap, HashSet, btree_map::Range}, fs::File, io::{BufReader, Cursor, Read, Seek, Write}, ops::{BitAnd, Not}};

use thiserror::Error;
use wgpu::naga::valid::FunctionError::InvalidCooperativeDataPointer;

use crate::{asset::{Asset, AssetLoader, font::Font}, types::BigEndian, utils::scanner::{Scanner, ScannerError}};

/// The structure for defining a TrueType font file.
#[derive(Debug, Default)]
pub struct Ttf;

#[derive(PartialEq, Eq, PartialOrd, Debug)]
struct CharacterGrouping {
    start: u32,
    end: u32,
    code: u32 
}

impl Ord for CharacterGrouping {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.start.cmp(&other.start)
    }
}


impl Asset for Ttf {}
impl Font for Ttf {}

/// An error that occurred while loading the TrueType font file format.
#[derive(Debug, Error)]
pub(crate) enum TtfLoadError {
    /// An error constructed from [`ScannerError`].
    #[error("scanner error: {0}")]
    ScannerError(#[from] ScannerError),
    
    /// An error constructed from [`std::io::Error`].
    #[error("io error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("unknown sfnt version: {0:X}")]
    /// An error for an unknown sfnt version in the offset table.
    UnknownSfntVersion(u32),

    #[error("no table found with the name: {expected}")]
    MissingTable { expected: String },

    #[error("the magic number was invalid: {0:X}")]
    InvalidMagicNumber(u32),
    
    #[error("unknown loc format")]
    UnknownLocFormat,

    #[error("unexpected {kind} tag: 0x{tag:X}")]
    UnexpectedTag { kind: String, tag: u32 },

    #[error("an unexpected error has occurred: {0}")]
    UnexpectedError(String)
}

#[derive(Default)]
pub(crate) struct TtfLoader {
    scanner: Option<Scanner<Cursor<Vec<u8>>>>,
    offset_subtable: Option<OffsetSubtable>,
    table_directory: Option<TableDirectory>
}

impl AssetLoader for TtfLoader {
    type Output = Ttf;
    type Error = TtfLoadError;

    fn load(&mut self, path: impl AsRef<str>) -> Result<Self::Output, Self::Error> {
        let bytes = std::fs::read(path.as_ref())?;
        self.scanner = Some(Scanner::new(Cursor::new(bytes.clone())));

        let mut scanner = Scanner::new(Cursor::new(bytes));
        
        self.offset_subtable = Some(self.load_offset_subtable()?);
        self.table_directory = Some(self.load_table_directory()?);


        dbg!(&self.table_directory);

        Ok(Ttf)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_font() {
        let mut loader = TtfLoader::default();
        let res = loader.load("JetBrainsMonoNL-Regular.ttf");
        println!("error: {res:?}");
        assert!(true);
    }
}


pub(crate) type TableDirectory = HashMap<TableKind, TableDirectoryEntry>;

impl TtfLoader {
    pub(crate) fn load_table_directory(&mut self) -> Result<TableDirectory, TtfLoadError> {
        let Some(scanner) = self.scanner.as_mut() else {
            return Err(TtfLoadError::UnexpectedError("the scanner has not been initialized".into()));
        };

        let Some(offset_subtable) = self.offset_subtable.as_mut() else {
            return Err(TtfLoadError::UnexpectedError("the offset subtable was not loaded".into()));
        };
        
        let mut directory = TableDirectory::default();

        for i in 0..offset_subtable.num_tables {
            let tag: TableKind = scanner.read_u32::<BigEndian>()?.try_into()?;

            let entry = TableDirectoryEntry {
                checksum: scanner.read_u32::<BigEndian>()?,
                offset: scanner.read_u32::<BigEndian>()?,
                length: scanner.read_u32::<BigEndian>()?,
            };

            directory.insert(tag, entry);
        }

        Ok(directory)
    }
}

#[derive(Debug)]
pub(crate) struct TableDirectoryEntry {
    checksum: u32,
    offset: u32,
    length: u32
}

#[derive(Debug, Hash, PartialEq, Eq)]
pub(crate) enum TableKind {
    /// Accent Attachment Table
    ACNT,
    /// Anchor Point Table
    ANKR, 
    /// Glyph Variations Table
    AVAR, 
    /// Bitmap Data Table
    BDAT, 
    /// Bitmap Header Table
    BHED, 
    /// Bitmap Location Table
    BLOC, 
    /// Baseline Table
    BSLN, 
    /// Character-to-Glyph Map Table
    CMAP, 
    /// Control Value Variations Table
    CVAR, 
    /// Control Value Table
    CVT , 
    /// Embedded Bitmap Scaling Table
    EBSC, 
    /// Font Descriptors Table
    FDSC, 
    /// Feature Name Table
    FEAT, 
    /// Font Metrics Table
    FMTX, 
    /// Font Family Compatibility Table
    FOND, 
    /// Font Program Table
    FPGM, 
    /// Font Variations Table
    FVAR, 
    /// Grid Fitting and Scan Procedure Table
    GASP,
    /// Glyph To Character Identifier Table
    GCID,
     
    GDEF,
    /// Glyph Outline Table
    GLYF, 
    /// Glyph Variations Table
    GVAR,
    /// Horizontal Device Metrics Table
    HDMX,
    /// Font Header Table
    HEAD,
    /// Horizontal Header Table
    HHEA,
    /// Horizontal Metrics Table
    HMTX,
    /// Heirarchical Glyph Variations Table
    HVGF,
    /// Heirarchical Variation Part Mapping Table
    HVPM, 
    /// Justification Table
    JUST,
    /// Kerning Table
    KERN,
    /// Extended Kerning Table
    KERX,
    /// Ligature Caret Table
    LCAR,
    /// Glyph Location Data Table
    LOCA,
    /// Language Tag Table
    LTAG,
    /// Maximum Profile Table
    MAXP,
    /// Metadata Table
    META,
    /// Glyph Metamorphosis Table
    MORT,
    /// Extended Glyph Metamorphosis Table
    MORX,
    /// Font Names Table
    NAME,
    /// Optical Bounds Table
    OPBD,
    /// OS/2 Compatability Table
    OS2 ,
    /// Glyph Name and PostScript Font Table
    POST,
    /// Control Value Program Table
    PREP,
    /// Glyph Properties Table
    PROP,
    /// Extended Bitmap Table
    SBIX,
    /// Tracking Table
    TRAK,
    /// Vertical Header Table
    VHEA,
    /// Vertical Metrics Table
    VMTX,
    /// Cross-Reference Table
    XREF,
    /// [Hermann] Zapf Table 
    ZAPF,
}

impl TryFrom<u32> for TableKind {
    type Error = TtfLoadError;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        let bytes = u32::to_be_bytes(value);
        let tag = match str::from_utf8(&bytes) {
            Ok(tag) => tag,
            Err(_) => return Err(TtfLoadError::UnexpectedError("unable to convert tag to utf8".into())),
        };

        match tag {
            "acnt" => Ok(TableKind::ACNT),
            "ankr" => Ok(TableKind::ANKR),
            "avar" => Ok(TableKind::AVAR),
            "bdat" => Ok(TableKind::BDAT),
            "bhed" => Ok(TableKind::BHED),
            "bloc" => Ok(TableKind::BLOC),
            "bsln" => Ok(TableKind::BSLN),
            "cmap" => Ok(TableKind::CMAP),
            "cvar" => Ok(TableKind::CVAR),
            "cvt " => Ok(TableKind::CVT),
            "EBSC" => Ok(TableKind::EBSC),
            "fdsc" => Ok(TableKind::FDSC),
            "feat" => Ok(TableKind::FEAT),
            "fmtx" => Ok(TableKind::FMTX),
            "fond" => Ok(TableKind::FOND),
            "fgpm" => Ok(TableKind::FPGM),
            "fvar" => Ok(TableKind::FVAR),
            "gasp" => Ok(TableKind::GASP),
            "gcid" => Ok(TableKind::GCID),
            "glyf" => Ok(TableKind::GLYF),
            "gvar" => Ok(TableKind::GVAR),
            "hdmx" => Ok(TableKind::HDMX),
            "head" => Ok(TableKind::HEAD),
            "hhea" => Ok(TableKind::HHEA),
            "hmtx" => Ok(TableKind::HMTX),
            "hvgf" => Ok(TableKind::HVGF),
            "hvpm" => Ok(TableKind::HVPM),
            "just" => Ok(TableKind::JUST),
            "kern" => Ok(TableKind::KERN),
            "kerx" => Ok(TableKind::KERX),
            "lcar" => Ok(TableKind::LCAR),
            "loca" => Ok(TableKind::LOCA),
            "ltag" => Ok(TableKind::LTAG),
            "maxp" => Ok(TableKind::MAXP),
            "meta" => Ok(TableKind::META),
            "mort" => Ok(TableKind::MORT),
            "morx" => Ok(TableKind::MORX),
            "name" => Ok(TableKind::NAME),
            "opbd" => Ok(TableKind::OPBD),
            "OS/2" => Ok(TableKind::OS2),
            "post" => Ok(TableKind::POST),
            "sbix" => Ok(TableKind::SBIX),
            "trak" => Ok(TableKind::TRAK),
            "vhea" => Ok(TableKind::VHEA),
            "vmtx" => Ok(TableKind::VMTX),
            "xref" => Ok(TableKind::XREF),
            "Zapf" => Ok(TableKind::ZAPF),
            _ => Err(TtfLoadError::UnexpectedTag { kind: "font directory".into(), tag: value })
        }
    }
}


#[derive(Debug)]
pub(crate) struct OffsetSubtable {
    scaler_type: ScalerType,
    num_tables: u16,
    entry_selector: u16,
    search_range: u16,
    range_shift: u16,
}

impl TtfLoader {
    pub(crate) fn load_offset_subtable(&mut self) -> Result<OffsetSubtable, TtfLoadError> {
        let Some(scanner) = self.scanner.as_mut() else { 
            return Err(TtfLoadError::UnexpectedError("scanner not initialized".into()));
        };
        
        Ok(OffsetSubtable { 
            scaler_type: scanner.read_u32::<BigEndian>()?.try_into()?, 
            num_tables: scanner.read_u16::<BigEndian>()?, 
            entry_selector: scanner.read_u16::<BigEndian>()?, 
            search_range: scanner.read_u16::<BigEndian>()?, 
            range_shift: scanner.read_u16::<BigEndian>()? 
        })
    }
}

#[derive(Debug)]
enum ScalerType {
    TrueType,
    PostScript,
    OpenType
}

impl TryFrom<u32> for ScalerType {
    type Error = TtfLoadError;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            0x00010000 | 0x74727565 => Ok(Self::TrueType),
            0x74797031              => Ok(Self::PostScript),
            0x4F54544F              => Ok(Self::OpenType),
            _                       => Err(TtfLoadError::UnexpectedTag { kind: "scaler".into(), tag: value })
        }
    }
}

