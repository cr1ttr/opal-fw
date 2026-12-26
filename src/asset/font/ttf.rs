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

use std::{collections::{HashMap, btree_map::Range}, fs::File, io::{BufReader, Cursor, Read, Write}, ops::{BitAnd, Not}};

use thiserror::Error;
use wgpu::naga::valid::FunctionError::InvalidCooperativeDataPointer;

use crate::{asset::{Asset, AssetLoader, font::Font}, types::BigEndian, utils::scanner::{Scanner, ScannerError}};

/// The structure for defining a TrueType font file.
#[derive(Default)]
pub struct Ttf {
    bytes: Vec<u8>,
    directories: HashMap<String, FontDirectory>,
    index_to_loc_fmt: i16,
    n_glyphs: u16,
    loca: Vec<u32>,
    cmap_offset: usize,
    cmap: Vec<CharacterGrouping>
}

impl Ttf {
    fn get_glyph_idx(&self, ch: char) -> Option<&CharacterGrouping> {
        let ch = ch as u32;

        let Ok(idx) = self.cmap.binary_search_by(|g| 
            if ch < g.start {
                std::cmp::Ordering::Greater
            } else if ch > g.end {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Equal
            }
        ) else { 
            return None; 
        };

        Some(&self.cmap[idx])
    }
}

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
pub enum TtfLoadError {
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


}

pub struct TtfLoader {}

impl AssetLoader for TtfLoader {
    type Output = Ttf;
    type Error = TtfLoadError;
    
    fn load(path: impl AsRef<str>) -> Result<Self::Output, Self::Error> {
        let path = path.as_ref();
        let bytes = std::fs::read(path)?;
        
        let mut ttf = Ttf { bytes: bytes.clone(), ..Default::default() };
        
        Self::read_tables(&mut ttf)?;
        Self::read_head_table(&mut ttf)?;
        Self::read_maxp_table(&mut ttf)?;
        Self::read_loca_table(&mut ttf)?;
        Self::read_cmap_table(&mut ttf)?;

        ttf.cmap.sort();

        if let Some(group) = ttf.get_glyph_idx('a') {
            let gid = ('a' as u32 - group.start) + group.code;
            let start = ttf.loca[gid as usize];
            let end = ttf.loca[gid as usize + 1];


            println!("{}..{}", ttf.loca[189], ttf.loca[190]);
        }



        Ok(ttf)
    }
}

impl TtfLoader {
    fn read_tables(ttf: &mut Ttf) -> Result<(), TtfLoadError> {
        let cursor = Cursor::new(&ttf.bytes);
        let mut scanner = Scanner::new(cursor);
    
        let sfnt_version = scanner.read_u32::<BigEndian>()?;
        
        let sfnt_version = match sfnt_version {
            0x00010000 => "TrueType",
            0x4F54544F => "OpenType", 
            _ => { return Err(TtfLoadError::UnknownSfntVersion(sfnt_version)); }
        };
        
        let n_tables = scanner.read_u16::<BigEndian>()?;
        scanner.skip_n_typed::<u16>(3)?;
    
        for i in 0..n_tables {
            let tag = scanner.read_string(4)?;
            let tag_trimmed = tag.trim();
            
            let _checksum = scanner.skip_n_typed::<u32>(1)?; 
    
            let offset = scanner.read_u32::<BigEndian>()?;
            let length = scanner.read_u32::<BigEndian>()?;
            
            ttf.directories.insert(tag_trimmed.to_string(), FontDirectory { offset, length });
        }
    
        Ok(())
    }
    
    fn read_head_table(ttf: &mut Ttf) -> Result<(), TtfLoadError> {
        let mut scanner = Scanner::new(Cursor::new(&ttf.bytes));
        
        if let Some(head) = ttf.directories.get(&String::from("head")) {
            scanner.jump_to_typed::<u8>(head.offset as usize)?;
            scanner.skip_n_typed::<u32>(3);
            
            let magic_number = scanner.read_u32::<BigEndian>()?;            
            if magic_number != 0x5F0F3CF5 { return Err(TtfLoadError::InvalidMagicNumber(magic_number)); }
            
            scanner.skip_n_typed::<u16>(2);
            scanner.skip_n_typed::<i64>(2);
            scanner.skip_n_typed::<i16>(4);
            scanner.skip_n_typed::<u16>(3);
            let index_to_loc_fmt = scanner.read_i16::<BigEndian>()?;
        } else {
            return Err(TtfLoadError::MissingTable { expected: String::from("head") })
        }
        
        Ok(())
    }

    fn read_maxp_table(ttf: &mut Ttf) -> Result<(), TtfLoadError>{
        let mut scanner = Scanner::new(Cursor::new(&ttf.bytes));

        if let Some(maxp) = ttf.directories.get(&String::from("maxp")) {
            scanner.jump_to_typed::<u8>(maxp.offset as usize + 4)?; // skip over first 4 bytes of the table
            ttf.n_glyphs = scanner.read_u16::<BigEndian>()?;
        } else {
            return Err(TtfLoadError::MissingTable { expected: String::from("maxp") });
        }
        
        Ok(())
    }
    
    fn read_loca_table(ttf: &mut Ttf) -> Result<(), TtfLoadError> {
        let mut scanner = Scanner::new(Cursor::new(&ttf.bytes));
        
        if let Some(loca) = ttf.directories.get(&String::from("loca")) {
            ttf.loca = vec![0_u32; ttf.n_glyphs as usize + 1];
            scanner.jump_to_typed::<u8>(loca.offset as usize);

            println!("pos: {}, offset: {}", scanner.scanner_pos()?, loca.offset);
            
            for i in 0..=ttf.n_glyphs {
                if ttf.index_to_loc_fmt == 0 {
                    ttf.loca[i as usize] =  scanner.read_u16::<BigEndian>()? as u32 * 2;
                } else if ttf.index_to_loc_fmt == 1 {
                    ttf.loca[i as usize] =  scanner.read_u32::<BigEndian>()?;
                } else {
                    return Err(TtfLoadError::UnknownLocFormat)
                }
            
                println!("loca: {}", ttf.loca[i as usize]);
            }
        }
        
        Ok(())
    }
    
    fn read_cmap_table(ttf: &mut Ttf) -> Result<(), TtfLoadError> {
        let mut scanner = Scanner::new(Cursor::new(&ttf.bytes));

        let mut cmap_tables: Vec<MappingTable> = vec![];

        if let Some(cmap) = ttf.directories.get(&String::from("cmap")) {
            ttf.cmap_offset = cmap.offset as usize;
            scanner.jump_to_typed::<u8>(cmap.offset as usize + 2); // jumps to cmap table and skips version
            
            let n_subtables = scanner.read_u16::<BigEndian>()?;

            for i in 0..n_subtables {
                let platform_id = scanner.read_u16::<BigEndian>()?;
                let platform_specific_id = scanner.read_u16::<BigEndian>()?;
                let platform_offset = scanner.read_u32::<BigEndian>()?;
                
                cmap_tables.push(MappingTable { platform: platform_id, platform_specific_id, offset: platform_offset });
            }
        } else {
            return Err(TtfLoadError::MissingTable { expected: String::from("cmap") })
        }

        let desired_cmap = {
            cmap_tables.iter().find(|t| {
                t.platform == 0 && t.platform_specific_id == 4
            }).unwrap_or(&cmap_tables[0])
        };

        scanner.jump_to_typed::<u8>(ttf.cmap_offset + desired_cmap.offset as usize)?;
        
        let fmt = scanner.read_u16::<BigEndian>()?;
        scanner.skip_n_typed::<u16>(1)?;
        let length = scanner.read_u32::<BigEndian>()?;
        let language = scanner.read_u32::<BigEndian>()?;
        let n_groups = scanner.read_u32::<BigEndian>()?;

        for n in 0..n_groups {
            let start = scanner.read_u32::<BigEndian>()?;
            let end = scanner.read_u32::<BigEndian>()?;
            let code = scanner.read_u32::<BigEndian>()?;
            ttf.cmap.push(CharacterGrouping { start, end, code });
        }

        Ok(())
    }

    fn read_glyph_table(ttf: &mut Ttf) {
        let mut scanner = Scanner::new(Cursor::new(&ttf.bytes));
    
    }
 }

#[derive(Debug)]
struct MappingTable {
    platform: u16,
    platform_specific_id: u16,
    offset: u32
}

#[derive(Debug)]
struct FontDirectory {
    offset: u32,
    length: u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_font() {
        let res = TtfLoader::load("JetBrainsMonoNL-Regular.ttf");
        assert!(true);
    }
}