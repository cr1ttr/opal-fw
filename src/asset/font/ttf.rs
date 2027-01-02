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

use std::{collections::{HashMap, HashSet, btree_map::Range}, fmt::{format, write}, fs::File, io::{BufReader, Cursor, Read, Seek, Write}, ops::{BitAnd, Not}};

use thiserror::Error;
use wgpu::naga::valid::FunctionError::InvalidCooperativeDataPointer;

use crate::{asset::{Asset, AssetLoader, font::{Font, ttf::TtfLoadError::UnexpectedError}}, types::BigEndian, utils::scanner::{Scanner, ScannerError}};

/// The structure for defining a TrueType font file.
#[derive(Debug, Default)]
pub struct Ttf;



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

    #[error("no table found with the name: {expected:?}")]
    MissingTable { expected: TableKind },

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
pub(crate) struct TtfLoader {}

impl AssetLoader for TtfLoader {
    type Output = Ttf;
    type Error = TtfLoadError;

    fn load(&mut self, path: impl AsRef<str>) -> Result<Self::Output, Self::Error> {
        let bytes = std::fs::read(path.as_ref())?;
        let mut scanner = Scanner::new(Cursor::new(bytes));
        
        let offset_subtable = self.load_offset_subtable(&mut scanner)?;
        let table_directory = self.load_table_directory(&mut scanner, offset_subtable.num_tables)?;
        let head_table = self.load_head_table(&mut scanner)?;
        
        let maximum_profile = self.load_maximum_profile_table(&mut scanner, match &table_directory.get(&TableKind::MAXP) {
            Some(maxp) => *maxp,
            None => return Err(TtfLoadError::MissingTable { expected: TableKind::MAXP }),
        })?;

        let loca_table = self.load_loca_table(
            &mut scanner, 
            match &table_directory.get(&TableKind::LOCA) {
                Some(loca) => *loca,
                None => return Err(TtfLoadError::MissingTable { expected: TableKind::LOCA }),
            },
            maximum_profile.num_glyphs, 
            head_table.index_to_loc_format
        )?;

        let cmap_idx = self.load_character_map_index(&mut scanner, match table_directory.get(&TableKind::CMAP) {
            Some(cmap) => cmap,
            None => return Err(TtfLoadError::MissingTable { expected: TableKind::CMAP }),
        })?;

        let cmap_subtables = self.load_character_map_encoding_subtables (
            cmap_idx.number_of_subtables, 
            &mut scanner
        )?;

        let desired_table = cmap_subtables.iter().find (
            |t| t.platform_id == PlatformId::Microsoft(MicrosoftPlatformIdSpecifier::UnicodeUcs)
        ).ok_or(TtfLoadError::UnexpectedError("couldn't find desired encoding table".into()))?;

        let Some(cmap) = table_directory.get(&TableKind::CMAP) else {
            return Err(TtfLoadError::MissingTable { expected: TableKind::CMAP });
        };

        let char_map = CharacterMap::load_from_scanner(
            &mut scanner, 
            &desired_table.platform_id, 
            cmap.offset as usize, 
            desired_table.offset as usize
        )?;

        let mut file = File::create("font-info.txt")?;
        writeln!(file, "----------------------------------------------");
        writeln!(file, "TrueType File Information");
        writeln!(file, "----------------------------------------------");
        writeln!(file, "{:#?}", offset_subtable);
        writeln!(file, "----------------------------------------------");
        writeln!(file, "{:#?}", table_directory);
        writeln!(file, "----------------------------------------------");
        writeln!(file, "{:#?}", maximum_profile);
        writeln!(file, "----------------------------------------------");
        writeln!(file, "{:#?}", head_table);
        writeln!(file, "----------------------------------------------");
        writeln!(file, "{:#?}", loca_table);
        writeln!(file, "----------------------------------------------");
        writeln!(file, "{:#?}", cmap_idx);
        writeln!(file, "----------------------------------------------");
        writeln!(file, "{:#?}", cmap_subtables);
        writeln!(file, "----------------------------------------------");
        writeln!(file, "{:#?}", char_map);        
        writeln!(file, "----------------------------------------------");

        match char_map {
            CharacterMap::FourByteSparse(cmap) => {
                let idx = match cmap.groups.find_group_idx_by_code_point('A' as u32) {
                    Ok(idx) => idx,
                    Err(_) => panic!(),
                };
                writeln!(file, "{:#?}", cmap.groups.0[idx]); 
            },
            _ => panic!()        
        }
        writeln!(file, "----------------------------------------------");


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
        println!("{res:?}");
        assert!(true);
    }
}


#[derive(Debug)]
pub(crate) enum CharacterMap {
    // Format 0
    SingleByte,     
    // Format 2
    CjkAsia,        
    // Format 4
    TwoByteSparse,  
    // Format 6
    TwoByteDense,   
    // Format 8
    MixedBytes,     
    // Format 10
    FourByteDense,  
    // Format 12
    FourByteSparse(FourByteSparseCharacterMap), 
    // Format 13
    LastResort,     
    // Format 14
    UnicodeVarSeq,  
}

impl CharacterMap {
    pub(crate) fn load_from_scanner (
        scanner: &mut TtfScanner,
        platform: &PlatformId,
        cmap_offset: usize,
        encoding_table_offset: usize
    ) -> Result<CharacterMap, TtfLoadError> {
        scanner.jump_to_typed::<u8>(encoding_table_offset + cmap_offset)?;

        let is_macintosh = match platform {
            PlatformId::Macintosh(_) => true,
            _ => false
        };

        let fmt_val = scanner.read_u16::<BigEndian>()?;

        let fmt = match fmt_val {
            12 => Self::FourByteSparse(Self::load_four_byte_sparse_map(scanner, is_macintosh)?),
            _ => {
                println!("{fmt_val}");
                return Err(TtfLoadError::UnexpectedError("unknown character map encoding format".into()))
            }
        };

        Ok(fmt)
    }

    pub(crate) fn load_four_byte_sparse_map (
        scanner: &mut TtfScanner,
        is_macintosh: bool
    ) -> Result<FourByteSparseCharacterMap, TtfLoadError> {
        let reserved = scanner.read_u16::<BigEndian>()?;
        let length = scanner.read_u32::<BigEndian>()?;
        let language: Option<MacintoshLanguageCode> = {
            let value = scanner.read_u32::<BigEndian>()?.try_into()?;
            
            match is_macintosh {
                true => Some(value),
                false => None,
            }
        };
        let n_groups = scanner.read_u32::<BigEndian>()?;

        let groups: CharacterGroups = {
            let mut groups = vec![];
            
            for _ in 0..n_groups {
                groups.push(CharacterGroup::load_from_scanner(scanner)?);
            }

            if !groups.is_sorted_by_key(|g| g.start_char_code) {
                groups.sort_by_key(|g| g.start_char_code);
            }

            CharacterGroups(groups)
        };

        Ok(FourByteSparseCharacterMap {
            reserved,
            length,
            language,
            n_groups,
            groups,
        })
    }
}


#[derive(Debug)]
pub(crate) struct FourByteSparseCharacterMap {
    reserved: u16,
    length: u32,
    language: Option<MacintoshLanguageCode>,
    n_groups: u32,
    groups: CharacterGroups
}

#[derive(Debug, PartialEq, Eq, PartialOrd)]
pub(crate) struct CharacterGroup {
    start_char_code: u32,
    end_char_code: u32,
    start_glyph_code: u32
}

impl Ord for CharacterGroup {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.start_char_code.cmp(&other.start_char_code)
    }
}

impl CharacterGroup {
    pub(crate) fn load_from_scanner (
        scanner: &mut TtfScanner
    ) -> Result<Self, TtfLoadError>{
        Ok(Self { 
            start_char_code: scanner.read_u32::<BigEndian>()?, 
            end_char_code: scanner.read_u32::<BigEndian>()?, 
            start_glyph_code: scanner.read_u32::<BigEndian>()? 
        })
    }
}

#[derive(Debug)]
struct CharacterGroups(Vec<CharacterGroup>);

impl CharacterGroups {
    pub(crate) fn find_group_idx_by_code_point(&self, cp: u32) -> Result<usize, usize> {
        self.0.binary_search_by(|g| {
            if cp < g.start_char_code {
                std::cmp::Ordering::Greater
            } else if cp > g.end_char_code {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Equal
            }
        })
    }
}

#[derive(Debug)]
pub(crate) struct FourByteDenseCharacterMap {
    reserved: u16,
    length: u32,
    language: Option<MacintoshLanguageCode>,
    start_char_code: u32,
    num_chars: u32,
    gylphs: u16
}


#[derive(Debug)]
pub(crate) struct SingleByteCharacterMap {
    length: u16,
    language: Option<MacintoshLanguageCode>,
    index_array: [u8; 256]
}

#[derive(Debug)]
pub(crate) struct TwoByteSparseCharacterMap {
    length: u16,
    language: Option<MacintoshLanguageCode>,
    seg_count_x2: u16,
    search_range: u16,
    entry_selector: u16,
    range_shift: u16,
    end_code: Vec<u16>,
    reserved_pad: u16,
    start_code: Vec<u16>,
    id_delta: Vec<u16>,
    id_range_offset: Vec<u16>,
    glyph_index_array: Vec<u16>
}


#[derive(Debug)]
pub(crate) struct CjkAsiaCharacterMap {
    length: u16,
    language: Option<MacintoshLanguageCode>,
    subheader_keys: [u16; 256],
    subheaders: Vec<SubheaderData>,
    glyph_index_array: Vec<u16>
}

#[derive(Debug)]
pub(crate) struct SubheaderData {
    first_code: u16,
    entry_count: u16,
    id_delta: i16,
    id_range_offset: u16
}

pub(crate) type TtfScanner = Scanner<Cursor<Vec<u8>>>;

pub(crate) type TableDirectory = HashMap<TableKind, TableDirectoryEntry>;



impl TtfLoader {
    pub(crate) fn load_table_directory (
        &mut self,
        scanner: &mut TtfScanner,
        num_tables: u16
    ) -> Result<TableDirectory, TtfLoadError> {
        let mut directory = TableDirectory::default();

        for i in 0..num_tables {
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
pub(crate) struct CharacterMapEncodingSubtable {
    platform_id: PlatformId,
    offset: u32

}


impl TtfLoader {
    pub(crate) fn load_character_map_encoding_subtables(
        &mut self,
        number_of_subtables: u16,
        scanner: &mut TtfScanner
    ) -> Result<Vec<CharacterMapEncodingSubtable>, TtfLoadError> {
        let mut subtables = vec![];
        
        for _ in 0..number_of_subtables {
            let id = scanner.read_u16::<BigEndian>()?;
            let id_specifier = scanner.read_u16::<BigEndian>()?;

            let id = match id {
                0 => PlatformId::Unicode(id_specifier.try_into()?),
                1 => PlatformId::Macintosh(id_specifier.try_into()?),
                3 => PlatformId::Microsoft(id_specifier.try_into()?),
                _ => return Err(TtfLoadError::UnexpectedError(format!("unexpected platform id from value ({id})")))
            };

            subtables.push (
                CharacterMapEncodingSubtable { 
                    platform_id: id,
                    offset: scanner.read_u32::<BigEndian>()?
                }
            );
        }

        Ok(subtables)
    }
}

#[derive(Debug, PartialEq)]
pub(crate) enum UnicodePlatformIdSpecifier {
    Version(f32),
    Iso10646,
    UnicodeBmp,
    UnicodeAny,
    UnicodeVariation,
    LastResort
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MacintoshLanguageCode {
    English,
    French,
    German,
    Italian,
    Dutch,
    Swedish,
    Spanish,
    Danish,
    Portuguese,
    Norwegian,
    Hebrew,
    Japanese,
    Arabic,
    Finnish,
    Greek,
    Icelandic,
    Maltese,
    Turkish,
    Croatian,
    ChineseTraditional,
    Urdu,
    Hindi,
    Thai,
    Korean,
    Lithuanian,
    Polish,
    Hungarian,
    Estonian,
    Latvian,
    Sami,
    FarsiPersian,
    Russian,
    ChineseSimplified,
    Flemish,
    IrishGaelic,
    Albanian,
    Romanian,
    Czech,
    Slovak,
    Slovenian,
    Yiddish,
    Serbian,
    Macedonian,
    Bulgarian,
    Ukrainian,
    Byelorussian,
    Uzbek,
    Kazakh,
    AzerbaijaniCyrillic,
    AzerbaijaniArabic,
    Armenian,
    Georgian,
    Moldavian,
    Kirghiz,
    Tajiki,
    Turkmen,
    MongolianTraditional,
    MongolianCyrillic,
    Pashto,
    Kurdish,
    Kashmiri,
    Sindhi,
    Tibetan,
    Nepali,
    Sanskrit,
    Marathi,
    Bengali,
    Assamese,
    Gujarati,
    Punjabi,
    Oriya,
    Malayalam,
    Kannada,
    Tamil,
    Telugu,
    Sinhalese,
    Burmese,
    Khmer,
    Lao,
    Vietnamese,
    Indonesian,
    Tagalog,
    MalayRoman,
    MalayArabic,
    Amharic,
    Tigrinya,
    Galla,
    Somali,
    Swahili,
    KinyarwandaRuanda,
    Rundi,
    NyanjaChewa,
    Malagasy,
    Esperanto,
    Welsh,
    Basque,
    Catalan,
    Latin,
    Quechua,
    Guarani,
    Aymara,
    Tatar,
    Uighur,
    Dzongkha,
    JavaneseRoman,
    SundaneseRoman,
    Galician,
    Afrikaans,
    Breton,
    Inuktitut,
    ScottishGaelic,
    ManxGaelic,
    IrishGaelicDotted,
    Tongan,
    GreekPolytonic,
    Greenlandic,
    AzerbaijaniRoman,
}

impl TryFrom<u16> for MacintoshLanguageCode {
    type Error = TtfLoadError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::English),
            1 => Ok(Self::French),
            2 => Ok(Self::German),
            3 => Ok(Self::Italian),
            4 => Ok(Self::Dutch),
            5 => Ok(Self::Swedish),
            6 => Ok(Self::Spanish),
            7 => Ok(Self::Danish),
            8 => Ok(Self::Portuguese),
            9 => Ok(Self::Norwegian),
            10 => Ok(Self::Hebrew),
            11 => Ok(Self::Japanese),
            12 => Ok(Self::Arabic),
            13 => Ok(Self::Finnish),
            14 => Ok(Self::Greek),
            15 => Ok(Self::Icelandic),
            16 => Ok(Self::Maltese),
            17 => Ok(Self::Turkish),
            18 => Ok(Self::Croatian),
            19 => Ok(Self::ChineseTraditional),
            20 => Ok(Self::Urdu),
            21 => Ok(Self::Hindi),
            22 => Ok(Self::Thai),
            23 => Ok(Self::Korean),
            24 => Ok(Self::Lithuanian),
            25 => Ok(Self::Polish),
            26 => Ok(Self::Hungarian),
            27 => Ok(Self::Estonian),
            28 => Ok(Self::Latvian),
            29 => Ok(Self::Sami),
            31 => Ok(Self::FarsiPersian),
            32 => Ok(Self::Russian),
            33 => Ok(Self::ChineseSimplified),
            34 => Ok(Self::Flemish),
            35 => Ok(Self::IrishGaelic),
            36 => Ok(Self::Albanian),
            37 => Ok(Self::Romanian),
            38 => Ok(Self::Czech),
            39 => Ok(Self::Slovak),
            40 => Ok(Self::Slovenian),
            41 => Ok(Self::Yiddish),
            42 => Ok(Self::Serbian),
            43 => Ok(Self::Macedonian),
            44 => Ok(Self::Bulgarian),
            45 => Ok(Self::Ukrainian),
            46 => Ok(Self::Byelorussian),
            47 => Ok(Self::Uzbek),
            48 => Ok(Self::Kazakh),
            49 => Ok(Self::AzerbaijaniCyrillic),
            50 => Ok(Self::AzerbaijaniArabic),
            51 => Ok(Self::Armenian),
            52 => Ok(Self::Georgian),
            53 => Ok(Self::Moldavian),
            54 => Ok(Self::Kirghiz),
            55 => Ok(Self::Tajiki),
            56 => Ok(Self::Turkmen),
            57 => Ok(Self::MongolianTraditional),
            58 => Ok(Self::MongolianCyrillic),
            59 => Ok(Self::Pashto),
            60 => Ok(Self::Kurdish),
            61 => Ok(Self::Kashmiri),
            62 => Ok(Self::Sindhi),
            63 => Ok(Self::Tibetan),
            64 => Ok(Self::Nepali),
            65 => Ok(Self::Sanskrit),
            66 => Ok(Self::Marathi),
            67 => Ok(Self::Bengali),
            68 => Ok(Self::Assamese),
            69 => Ok(Self::Gujarati),
            70 => Ok(Self::Punjabi),
            71 => Ok(Self::Oriya),
            72 => Ok(Self::Malayalam),
            73 => Ok(Self::Kannada),
            74 => Ok(Self::Tamil),
            75 => Ok(Self::Telugu),
            76 => Ok(Self::Sinhalese),
            77 => Ok(Self::Burmese),
            78 => Ok(Self::Khmer),
            79 => Ok(Self::Lao),
            80 => Ok(Self::Vietnamese),
            81 => Ok(Self::Indonesian),
            82 => Ok(Self::Tagalog),
            83 => Ok(Self::MalayRoman),
            84 => Ok(Self::MalayArabic),
            85 => Ok(Self::Amharic),
            86 => Ok(Self::Tigrinya),
            87 => Ok(Self::Galla),
            88 => Ok(Self::Somali),
            89 => Ok(Self::Swahili),
            90 => Ok(Self::KinyarwandaRuanda),
            91 => Ok(Self::Rundi),
            92 => Ok(Self::NyanjaChewa),
            93 => Ok(Self::Malagasy),
            94 => Ok(Self::Esperanto),
            128 => Ok(Self::Welsh),
            129 => Ok(Self::Basque),
            130 => Ok(Self::Catalan),
            131 => Ok(Self::Latin),
            132 => Ok(Self::Quechua),
            133 => Ok(Self::Guarani),
            134 => Ok(Self::Aymara),
            135 => Ok(Self::Tatar),
            136 => Ok(Self::Uighur),
            137 => Ok(Self::Dzongkha),
            138 => Ok(Self::JavaneseRoman),
            139 => Ok(Self::SundaneseRoman),
            140 => Ok(Self::Galician),
            141 => Ok(Self::Afrikaans),
            142 => Ok(Self::Breton),
            143 => Ok(Self::Inuktitut),
            144 => Ok(Self::ScottishGaelic),
            145 => Ok(Self::ManxGaelic),
            146 => Ok(Self::IrishGaelicDotted),
            147 => Ok(Self::Tongan),
            148 => Ok(Self::GreekPolytonic),
            149 => Ok(Self::Greenlandic),
            150 => Ok(Self::AzerbaijaniRoman),
            _ => Err(TtfLoadError::UnexpectedError("couldn't create a macintosh language code from value".into())),
        }
    }
}

impl TryFrom<u32> for MacintoshLanguageCode {
    type Error = TtfLoadError;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::English),
            1 => Ok(Self::French),
            2 => Ok(Self::German),
            3 => Ok(Self::Italian),
            4 => Ok(Self::Dutch),
            5 => Ok(Self::Swedish),
            6 => Ok(Self::Spanish),
            7 => Ok(Self::Danish),
            8 => Ok(Self::Portuguese),
            9 => Ok(Self::Norwegian),
            10 => Ok(Self::Hebrew),
            11 => Ok(Self::Japanese),
            12 => Ok(Self::Arabic),
            13 => Ok(Self::Finnish),
            14 => Ok(Self::Greek),
            15 => Ok(Self::Icelandic),
            16 => Ok(Self::Maltese),
            17 => Ok(Self::Turkish),
            18 => Ok(Self::Croatian),
            19 => Ok(Self::ChineseTraditional),
            20 => Ok(Self::Urdu),
            21 => Ok(Self::Hindi),
            22 => Ok(Self::Thai),
            23 => Ok(Self::Korean),
            24 => Ok(Self::Lithuanian),
            25 => Ok(Self::Polish),
            26 => Ok(Self::Hungarian),
            27 => Ok(Self::Estonian),
            28 => Ok(Self::Latvian),
            29 => Ok(Self::Sami),
            31 => Ok(Self::FarsiPersian),
            32 => Ok(Self::Russian),
            33 => Ok(Self::ChineseSimplified),
            34 => Ok(Self::Flemish),
            35 => Ok(Self::IrishGaelic),
            36 => Ok(Self::Albanian),
            37 => Ok(Self::Romanian),
            38 => Ok(Self::Czech),
            39 => Ok(Self::Slovak),
            40 => Ok(Self::Slovenian),
            41 => Ok(Self::Yiddish),
            42 => Ok(Self::Serbian),
            43 => Ok(Self::Macedonian),
            44 => Ok(Self::Bulgarian),
            45 => Ok(Self::Ukrainian),
            46 => Ok(Self::Byelorussian),
            47 => Ok(Self::Uzbek),
            48 => Ok(Self::Kazakh),
            49 => Ok(Self::AzerbaijaniCyrillic),
            50 => Ok(Self::AzerbaijaniArabic),
            51 => Ok(Self::Armenian),
            52 => Ok(Self::Georgian),
            53 => Ok(Self::Moldavian),
            54 => Ok(Self::Kirghiz),
            55 => Ok(Self::Tajiki),
            56 => Ok(Self::Turkmen),
            57 => Ok(Self::MongolianTraditional),
            58 => Ok(Self::MongolianCyrillic),
            59 => Ok(Self::Pashto),
            60 => Ok(Self::Kurdish),
            61 => Ok(Self::Kashmiri),
            62 => Ok(Self::Sindhi),
            63 => Ok(Self::Tibetan),
            64 => Ok(Self::Nepali),
            65 => Ok(Self::Sanskrit),
            66 => Ok(Self::Marathi),
            67 => Ok(Self::Bengali),
            68 => Ok(Self::Assamese),
            69 => Ok(Self::Gujarati),
            70 => Ok(Self::Punjabi),
            71 => Ok(Self::Oriya),
            72 => Ok(Self::Malayalam),
            73 => Ok(Self::Kannada),
            74 => Ok(Self::Tamil),
            75 => Ok(Self::Telugu),
            76 => Ok(Self::Sinhalese),
            77 => Ok(Self::Burmese),
            78 => Ok(Self::Khmer),
            79 => Ok(Self::Lao),
            80 => Ok(Self::Vietnamese),
            81 => Ok(Self::Indonesian),
            82 => Ok(Self::Tagalog),
            83 => Ok(Self::MalayRoman),
            84 => Ok(Self::MalayArabic),
            85 => Ok(Self::Amharic),
            86 => Ok(Self::Tigrinya),
            87 => Ok(Self::Galla),
            88 => Ok(Self::Somali),
            89 => Ok(Self::Swahili),
            90 => Ok(Self::KinyarwandaRuanda),
            91 => Ok(Self::Rundi),
            92 => Ok(Self::NyanjaChewa),
            93 => Ok(Self::Malagasy),
            94 => Ok(Self::Esperanto),
            128 => Ok(Self::Welsh),
            129 => Ok(Self::Basque),
            130 => Ok(Self::Catalan),
            131 => Ok(Self::Latin),
            132 => Ok(Self::Quechua),
            133 => Ok(Self::Guarani),
            134 => Ok(Self::Aymara),
            135 => Ok(Self::Tatar),
            136 => Ok(Self::Uighur),
            137 => Ok(Self::Dzongkha),
            138 => Ok(Self::JavaneseRoman),
            139 => Ok(Self::SundaneseRoman),
            140 => Ok(Self::Galician),
            141 => Ok(Self::Afrikaans),
            142 => Ok(Self::Breton),
            143 => Ok(Self::Inuktitut),
            144 => Ok(Self::ScottishGaelic),
            145 => Ok(Self::ManxGaelic),
            146 => Ok(Self::IrishGaelicDotted),
            147 => Ok(Self::Tongan),
            148 => Ok(Self::GreekPolytonic),
            149 => Ok(Self::Greenlandic),
            150 => Ok(Self::AzerbaijaniRoman),
            _ => Err(TtfLoadError::UnexpectedError("couldn't create a macintosh language code from value".into())),
        }
    }
}


#[derive(Debug, PartialEq, Eq)]
pub(crate) enum MicrosoftPlatformIdSpecifier {
    Symbol,
    UnicodeBmp,
    ShiftJis,
    Prc,
    BigFive,
    Johab,
    UnicodeUcs
}

impl TryFrom<u16> for MicrosoftPlatformIdSpecifier {
    type Error = TtfLoadError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Symbol),
            1 => Ok(Self::UnicodeBmp),
            2 => Ok(Self::ShiftJis),
            3 => Ok(Self::Prc),
            4 => Ok(Self::BigFive),
            5 => Ok(Self::Johab),
            10 => Ok(Self::UnicodeUcs),
            _ => Err(TtfLoadError::UnexpectedError(format!("unexpected microsoft platform specifier id from value ({value})")))
        }
    }
}


#[derive(Debug, PartialEq)]
pub(crate) enum PlatformId {
    Unicode(UnicodePlatformIdSpecifier),
    Macintosh(MacintoshPlatformIdSpecifier),
    Microsoft(MicrosoftPlatformIdSpecifier)
}

#[derive(Debug, PartialEq, Eq)]
pub (crate) enum MacintoshPlatformIdSpecifier {
    Roman,
    Japanese,
    TraditionalChinese,
    Korean,
    Arabic,
    Hebrew,
    Greek,
    Russian,
    RSymbol,
    Devangari,
    Gurmukhi,
    Gujarati,
    Oriya,
    Bengali,
    Tamil,
    Telugu,
    Kannada,
    Malayalam,
    Sinhalese,
    Burmese,
    Khmer,
    Thai,
    Laotian,
    Georgian,
    Armenian,
    SimplifiedChinese,
    Tibetan,
    Mongolian,
    Geez,
    Slavic,
    Vietnamese,
    Sindhi,
    Uninterpreted
}

impl TryFrom<u16> for MacintoshPlatformIdSpecifier {
    type Error = TtfLoadError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Roman),
            1 => Ok(Self::Japanese),
            2 => Ok(Self::TraditionalChinese),
            3 => Ok(Self::Korean),
            4 => Ok(Self::Arabic),
            5 => Ok(Self::Hebrew),
            6 => Ok(Self::Greek),
            7 => Ok(Self::Russian),
            8 => Ok(Self::RSymbol),
            9 => Ok(Self::Devangari),
            10 => Ok(Self::Gurmukhi),
            11 => Ok(Self::Gujarati),
            12 => Ok(Self::Oriya),
            13 => Ok(Self::Bengali),
            14 => Ok(Self::Tamil),
            15 => Ok(Self::Telugu),
            16 => Ok(Self::Kannada),
            17 => Ok(Self::Malayalam),
            18 => Ok(Self::Sinhalese),
            19 => Ok(Self::Burmese),
            20 => Ok(Self::Khmer),
            21 => Ok(Self::Thai),
            22 => Ok(Self::Laotian),
            23 => Ok(Self::Georgian),
            24 => Ok(Self::Armenian),
            25 => Ok(Self::SimplifiedChinese),
            26 => Ok(Self::Tibetan),
            27 => Ok(Self::Mongolian),
            28 => Ok(Self::Geez),
            29 => Ok(Self::Slavic),
            30 => Ok(Self::Vietnamese),
            31 => Ok(Self::Sindhi),
            32 => Ok(Self::Uninterpreted),
            _ => Err(TtfLoadError::UnexpectedError(format!("unexpected macintosh platform specifier id from value ({value})")))
        }
    }
}


impl TryFrom<u16> for UnicodePlatformIdSpecifier {
    type Error = TtfLoadError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Version(1.0)),
            1 => Ok(Self::Version(1.1)),
            2 => Ok(Self::Iso10646),
            3 => Ok(Self::UnicodeBmp),
            4 => Ok(Self::UnicodeAny),
            5 => Ok(Self::UnicodeVariation),
            6 => Ok(Self::LastResort),
            _ => Err(TtfLoadError::UnexpectedError(format!("unexpected macintosh platform specifier id form value ({value})")))
        }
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
    /// Glyph Definition Table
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
            "fpgm" => Ok(TableKind::FPGM),
            "fvar" => Ok(TableKind::FVAR),
            "gasp" => Ok(TableKind::GASP),
            "gcid" => Ok(TableKind::GCID),
            "GDEF" => Ok(TableKind::GDEF),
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
            "prep" => Ok(TableKind::PREP),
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
    pub(crate) fn load_offset_subtable(
        &mut self, 
        scanner: &mut Scanner<Cursor<Vec<u8>>>,
    ) -> Result<OffsetSubtable, TtfLoadError> {        
        Ok(OffsetSubtable { 
            scaler_type: scanner.read_u32::<BigEndian>()?.try_into()?, 
            num_tables: scanner.read_u16::<BigEndian>()?, 
            entry_selector: scanner.read_u16::<BigEndian>()?, 
            search_range: scanner.read_u16::<BigEndian>()?, 
            range_shift: scanner.read_u16::<BigEndian>()? 
        })
    }
}

/// Display Only Signed Fixed Point 16.16 Type
#[derive(Debug, Default)]
struct IFixed16_16(i32);

impl std::fmt::Display for IFixed16_16 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let whole = self.0 >> 16;
        let frac = self.0 & 0x0000_FFFF;
        write!(f, "{whole}.{frac}")
    }
}

#[derive(Debug)]
pub(crate) struct GlyphDataLocation(Vec<u32>);


impl TtfLoader {
    pub fn load_loca_table (
        &mut self, 
        scanner: &mut TtfScanner,
        entry: &TableDirectoryEntry,
        num_glyphs: u16,
        loc_format: i16 
    ) -> Result<GlyphDataLocation, TtfLoadError> {
        scanner.jump_to_typed::<u8>(entry.offset as usize);

        let n = num_glyphs + 1;
        let mut loca = vec![0_u32; n as usize];

        if loc_format != 1 && loc_format != 0 {
            return Err(TtfLoadError::UnknownLocFormat);
        }

        for _ in 0..n {
            if loc_format == 0 {
                let val = scanner.read_u16::<BigEndian>()? as u32 * 2;
                loca.push(val);
            } else if loc_format == 1 {
                let val = scanner.read_u32::<BigEndian>()?;
                loca.push(val);
            }
        };

        Ok(GlyphDataLocation(loca))
    }
}


impl std::ops::Deref for GlyphDataLocation {
    type Target = Vec<u32>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Default)]
pub(crate) struct HeadTable {
    version: IFixed16_16,
    font_revision: IFixed16_16,
    checksum_adjustment: u32,
    magic_number: u32,
    flags: u16,
    units_per_em: u16,
    created: i64,
    modified: i64,
    x_min: i16,
    x_max: i16,
    y_min: i16,
    y_max: i16,
    mac_style: u16,
    lowest_rec_ppem: u16,
    font_direction_hint: i16,
    index_to_loc_format: i16,
    glyph_data_format: i16
}

impl TtfLoader {
    pub(crate) fn load_head_table (
        &mut self,
        scanner: &mut TtfScanner
    ) -> Result<HeadTable, TtfLoadError> {
        Ok(HeadTable {
            version: IFixed16_16(scanner.read_i32::<BigEndian>()?),
            font_revision: IFixed16_16(scanner.read_i32::<BigEndian>()?),
            checksum_adjustment: scanner.read_u32::<BigEndian>()?,
            magic_number: scanner.read_u32::<BigEndian>()?,
            flags: scanner.read_u16::<BigEndian>()?,
            units_per_em: scanner.read_u16::<BigEndian>()?,
            created: scanner.read_i64::<BigEndian>()?,
            modified: scanner.read_i64::<BigEndian>()?,
            x_min: scanner.read_i16::<BigEndian>()?,
            x_max: scanner.read_i16::<BigEndian>()?,
            y_min: scanner.read_i16::<BigEndian>()?,
            y_max: scanner.read_i16::<BigEndian>()?,
            mac_style: scanner.read_u16::<BigEndian>()?,
            lowest_rec_ppem: scanner.read_u16::<BigEndian>()?,
            font_direction_hint: scanner.read_i16::<BigEndian>()?,
            index_to_loc_format: scanner.read_i16::<BigEndian>()?,
            glyph_data_format: scanner.read_i16::<BigEndian>()?,
        })
    }
}

#[derive(Default, Debug)]
pub(crate) struct CharacterMapIndex {
    version: u16,
    number_of_subtables: u16
}

impl TtfLoader {
    pub fn load_character_map_index (
        &mut self,
        scanner: &mut TtfScanner,
        table: &TableDirectoryEntry
    ) -> Result<CharacterMapIndex, TtfLoadError> {
        scanner.jump_to_typed::<u8>(table.offset as usize)?;

        Ok(CharacterMapIndex { 
            version: scanner.read_u16::<BigEndian>()?, 
            number_of_subtables: scanner.read_u16::<BigEndian>()?
        })
    }
}



#[derive(Default, Debug)]
// I really only care about `version` and `num_glyphs` atm...
// Everything else can be ignored for now...
// This is also not including the fact that opentype fonts using CFF tables only use the first 6 bytes
pub(crate) struct MaximumProfileTable {
    version: IFixed16_16,
    num_glyphs: u16,
    max_points: Option<u16>,
    max_contours: Option<u16>,
    max_component_points: Option<u16>,
    max_component_contours: Option<u16>,
    max_zones: Option<u16>,
    max_twighlight_points: Option<u16>,
    max_storage: Option<u16>,
    max_function_defs: Option<u16>,
    max_instruction_defs: Option<u16>,
    max_stack_elements: Option<u16>,
    max_size_of_instructions: Option<u16>,
    max_component_elements: Option<u16>,
    max_component_depth: Option<u16>
}

impl TtfLoader {
    pub fn load_maximum_profile_table (
        &mut self,
        scanner: &mut TtfScanner,
        table_directory: &TableDirectoryEntry,
    ) -> Result<MaximumProfileTable, TtfLoadError> {
        scanner.jump_to_typed::<u8>(table_directory.offset as usize);

        let mut maxp = MaximumProfileTable::default();

        maxp.version = IFixed16_16(scanner.read_i32::<BigEndian>()?);
        maxp.num_glyphs = scanner.read_u16::<BigEndian>()?;

        Ok(maxp)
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

