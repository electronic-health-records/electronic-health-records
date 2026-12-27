//! Given names that are one name in two languages: `David` in English and `Dafydd` in Welsh (GN-8).
//!
//! It is a reason for a person to look at two records and never a reason to link them: a pair scores what a nickname
//! scores, below `min_given_for_auto`, and the checks before an automatic link are made on the names as they are spelled.
//! Dafydd is a name of its own and not a spelling of David: many people have the one and have never used the other.
//!
//! **Where the list comes from.** The author chose common names, and kept those that Wikidata says are "said to be the same
//! as" the English one (property P460; its data is CC0, free to use), read on 2026-12-27. The two numbers of a row are the
//! Wikidata items. Its links alone are not enough to go by: they also join Henry to Eiríkur and Buffy to Tinna. The language
//! is Wikidata's too, except for Eibhlín, Bríd, Seán, Séamus, Helena, Isabel, where it names none or others and the author
//! gave it. **No speaker of any of these languages has read the list.**
//!
//! Each form is listed against the English name only, so `Jean` and `Juan` are not joined. Other languages are not here.

use serde::{Deserialize, Serialize};

/// A language of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NameLanguage {
    /// English.
    #[serde(rename = "en")]
    English,
    /// Welsh.
    #[serde(rename = "cy")]
    Welsh,
    /// Irish.
    #[serde(rename = "ga")]
    Irish,
    /// French.
    #[serde(rename = "fr")]
    French,
    /// German.
    #[serde(rename = "de")]
    German,
    /// Spanish.
    #[serde(rename = "es")]
    Spanish,
    /// Italian.
    #[serde(rename = "it")]
    Italian,
    /// Portuguese.
    #[serde(rename = "pt")]
    Portuguese,
    /// Polish.
    #[serde(rename = "pl")]
    Polish,
}

impl NameLanguage {
    /// Every one, in the order they are listed to a reader.
    pub const ALL: [Self; 9] = [
        Self::English,
        Self::Welsh,
        Self::Irish,
        Self::French,
        Self::German,
        Self::Spanish,
        Self::Italian,
        Self::Portuguese,
        Self::Polish,
    ];

    /// Its name in English.
    #[must_use]
    pub const fn in_english(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Welsh => "Welsh",
            Self::Irish => "Irish",
            Self::French => "French",
            Self::German => "German",
            Self::Spanish => "Spanish",
            Self::Italian => "Italian",
            Self::Portuguese => "Portuguese",
            Self::Polish => "Polish",
        }
    }

    /// Its name in itself, which needs no translating.
    #[must_use]
    pub const fn in_itself(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Welsh => "Cymraeg",
            Self::Irish => "Gaeilge",
            Self::French => "Français",
            Self::German => "Deutsch",
            Self::Spanish => "Español",
            Self::Italian => "Italiano",
            Self::Portuguese => "Português",
            Self::Polish => "Polski",
        }
    }

    const fn bit(self) -> u16 {
        match self {
            Self::English => 1,
            Self::Welsh => 2,
            Self::Irish => 4,
            Self::French => 8,
            Self::German => 16,
            Self::Spanish => 32,
            Self::Italian => 64,
            Self::Portuguese => 128,
            Self::Polish => 256,
        }
    }
}

/// Some of the languages of the list. In JSON, a list of their codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(into = "Vec<NameLanguage>", from = "Vec<NameLanguage>")]
pub struct NameLanguages(u16);

impl NameLanguages {
    /// Whether there are none.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// These and those.
    #[must_use]
    pub const fn and(self, others: Self) -> Self {
        Self(self.0 | others.0)
    }

    /// Each of them, English first.
    pub fn iter(self) -> impl Iterator<Item = NameLanguage> {
        NameLanguage::ALL
            .into_iter()
            .filter(move |l| self.0 & l.bit() != 0)
    }
}

impl From<NameLanguages> for Vec<NameLanguage> {
    fn from(some: NameLanguages) -> Self {
        some.iter().collect()
    }
}

impl From<Vec<NameLanguage>> for NameLanguages {
    fn from(list: Vec<NameLanguage>) -> Self {
        list.into_iter()
            .fold(Self::default(), |all, l| all.and(Self(l.bit())))
    }
}

use NameLanguage::{French, German, Irish, Italian, Polish, Portuguese, Spanish, Welsh};

/// The language, the English name and the other, each folded and in plain letters, and the Wikidata item of each.
const FORMS: &[(NameLanguage, &str, &str, u32, u32)] = &[
    (Welsh, "catherine", "catrin", 2_218_095, 20_155_836),
    (Welsh, "david", "dafydd", 18_057_751, 19_844_617),
    (Welsh, "edward", "iorwerth", 278_835, 6_063_951),
    (Welsh, "elizabeth", "bethan", 385_468, 21_069_198),
    (Welsh, "ellen", "elen", 2_235_472, 11_967_041),
    (Welsh, "george", "sior", 15_921_732, 19_660_011), // Siôr
    (Welsh, "henry", "harri", 1_158_477, 1_586_107),
    (Welsh, "hugh", "huw", 839_387, 18_145_318),
    (Welsh, "jane", "sian", 1_682_564, 1_253_345), // Siân
    (Welsh, "janet", "sioned", 13_553_631, 21_964_224),
    (Welsh, "joan", "siwan", 18_219_684, 21_573_049),
    (Welsh, "john", "ieuan", 4_925_477, 2_449_962),
    (Welsh, "john", "ifan", 4_925_477, 15_733_003),
    (Welsh, "john", "ioan", 4_925_477, 931_093),
    (Welsh, "john", "iwan", 4_925_477, 19_967_521),
    (Welsh, "john", "sion", 4_925_477, 7_533_488), // Siôn
    (Welsh, "lewis", "lewys", 768_196, 22_002_019),
    (Welsh, "louis", "lewys", 2_897_866, 22_002_019),
    (Welsh, "lucy", "lleucu", 13_365_715, 19_008_026),
    (Welsh, "luke", "luc", 4_927_045, 15_262_570),
    (Welsh, "margaret", "marged", 4_963_612, 18_761_819),
    (Welsh, "mary", "mair", 734_578, 42_391_243),
    (Welsh, "mary", "mari", 734_578, 3_195_783),
    (Welsh, "michael", "mihangel", 4_927_524, 21_572_622),
    (Welsh, "owen", "owain", 3_887_735, 1_171_555),
    (Welsh, "robert", "robat", 4_927_937, 21_877_219),
    (Welsh, "stephen", "steffan", 4_927_100, 18_132_297),
    (Welsh, "thomas", "tomos", 16_428_906, 21_573_291),
    (Welsh, "william", "gwilym", 12_344_159, 21_061_069),
    (Welsh, "william", "wiliam", 12_344_159, 21_193_134),
    (Irish, "bridget", "brid", 913_810, 26_235_189), // Bríd
    (Irish, "eileen", "eibhlin", 1_303_942, 19_888_946), // Eibhlín
    (Irish, "elizabeth", "eilis", 385_468, 62_919_056), // Éilís
    (Irish, "james", "seamas", 677_191, 125_521_784), // Séamas
    (Irish, "james", "seamus", 677_191, 2_262_068),  // Séamus
    (Irish, "janet", "sinead", 13_553_631, 25_229_903), // Sinéad
    (Irish, "joan", "siobhan", 18_219_684, 937_579), // Siobhán
    (Irish, "john", "sean", 4_925_477, 2_262_123),   // Seán
    (Irish, "joseph", "seosamh", 471_788, 107_307_634),
    (Irish, "kevin", "caoimhin", 605_834, 5_034_360), // Caoimhín
    (Irish, "martin", "mairtin", 18_002_399, 37_287_366), // Máirtín
    (Irish, "michael", "micheal", 4_927_524, 1_957_761), // Mícheál
    (Irish, "patrick", "padraig", 18_002_623, 2_120_108), // Pádraig
    (Irish, "peter", "peadar", 2_793_400, 21_129_916),
    (Irish, "thomas", "tomas", 16_428_906, 19_888_139), // Tomás
    (French, "alexander", "alexandre", 923, 16_002_466),
    (French, "andrew", "andre", 18_042_461, 6_298_851), // André
    (French, "anthony", "antoine", 12_241_622, 15_235_674),
    (French, "bridget", "brigitte", 913_810, 18_175_370),
    (French, "dennis", "denis", 639_292, 1_187_221),
    (French, "edward", "edouard", 278_835, 221_774), // Édouard
    (French, "francis", "francois", 1_441_346, 1_166_840), // François
    (French, "george", "georges", 15_921_732, 15_921_764),
    (French, "gregory", "gregoire", 922_983, 19_819_806), // Grégoire
    (French, "helen", "helene", 13_376_892, 12_364_182),  // Hélène
    (French, "henry", "henri", 1_158_477, 1_605_665),
    (French, "james", "jacques", 677_191, 941_049),
    (French, "jane", "jeanne", 1_682_564, 2_438_057),
    (French, "john", "jean", 4_925_477, 7_521_081),
    (French, "julian", "julien", 17_856_012, 2_780_036),
    (French, "lawrence", "laurent", 15_635_788, 16_763_977),
    (French, "lucy", "lucie", 13_365_715, 1_617_357),
    (French, "luke", "luc", 4_927_045, 15_262_570),
    (French, "margaret", "marguerite", 4_963_612, 1_587_821),
    (French, "mark", "marc", 13_610_143, 17_520_944),
    (French, "mary", "marie", 734_578, 632_104),
    (French, "michael", "michel", 4_927_524, 14_626_626),
    (French, "nicholas", "nicolas", 42_771, 7_029_481),
    (French, "peter", "pierre", 2_793_400, 2_093_070),
    (French, "stephen", "etienne", 4_927_100, 15_727_982), // Étienne
    (French, "william", "guillaume", 12_344_159, 18_190_448),
    (German, "andrew", "andreas", 18_042_461, 4_926_263),
    (German, "anthony", "anton", 12_241_622, 5_401_576),
    (German, "catherine", "katharina", 2_218_095, 16_277_712),
    (German, "charles", "karl", 2_958_359, 15_731_830),
    (German, "christopher", "christoph", 1_084_472, 17_689_481),
    (German, "eve", "eva", 2_693_525, 829_665),
    (German, "francis", "franz", 1_441_346, 4_925_932),
    (German, "frederick", "friedrich", 3_273_004, 14_038_597),
    (German, "geoffrey", "gottfried", 7_041_317, 16_746_939),
    (German, "george", "georg", 15_921_732, 1_985_538),
    (German, "henry", "heinrich", 1_158_477, 2_018_484),
    (German, "james", "jakob", 677_191, 16_747_395),
    (German, "john", "hans", 4_925_477, 632_842),
    (German, "john", "johann", 4_925_477, 11_122_389),
    (German, "john", "johannes", 4_925_477, 2_117_521),
    (German, "lawrence", "lorenz", 15_635_788, 15_635_254),
    (German, "lewis", "ludwig", 768_196, 14_159_020),
    (German, "louis", "ludwig", 2_897_866, 14_159_020),
    (German, "margaret", "margarete", 4_963_612, 17_456_902),
    (German, "mary", "maria", 734_578, 325_872),
    (German, "nicholas", "nikolaus", 42_771, 15_728_996),
    (German, "philip", "philipp", 827_311, 18_145_728),
    (German, "stephen", "stefan", 4_927_100, 4_927_128),
    (German, "stephen", "stephan", 4_927_100, 15_727_905),
    (German, "william", "wilhelm", 12_344_159, 11_027_623),
    (Spanish, "albert", "alberto", 577_011, 16_799_105),
    (Spanish, "alexander", "alejandro", 923, 1_707_169),
    (Spanish, "alfred", "alfredo", 3_480_335, 645_734),
    (Spanish, "andrew", "andres", 18_042_461, 51_394), // Andrés
    (Spanish, "anne", "ana", 564_684, 482_671),
    (Spanish, "anthony", "antonio", 12_241_622, 7_141_520),
    (Spanish, "catherine", "catalina", 2_218_095, 5_051_251),
    (Spanish, "charles", "carlos", 2_958_359, 364_753),
    (Spanish, "christopher", "cristobal", 1_084_472, 18_220_000), // Cristóbal
    (Spanish, "edward", "eduardo", 278_835, 18_130_894),
    (Spanish, "elizabeth", "isabel", 385_468, 4_218_918),
    (Spanish, "eve", "eva", 2_693_525, 829_665),
    (Spanish, "francis", "francisco", 1_441_346, 7_201_446),
    (Spanish, "frederick", "federico", 3_273_004, 17_539_144),
    (Spanish, "george", "jorge", 15_921_732, 14_346_236),
    (Spanish, "helen", "elena", 13_376_892, 1_209_486),
    (Spanish, "henry", "enrique", 1_158_477, 681_468),
    (Spanish, "james", "diego", 677_191, 3_579_048),
    (Spanish, "james", "santiago", 677_191, 13_422_956),
    (Spanish, "jane", "juana", 1_682_564, 10_862_524),
    (Spanish, "john", "juan", 4_925_477, 475_210),
    (Spanish, "joseph", "jose", 471_788, 2_190_619), // José
    (Spanish, "laurence", "lorenzo", 18_325_151, 4_267_021),
    (Spanish, "lawrence", "lorenzo", 15_635_788, 4_267_021),
    (Spanish, "louis", "luis", 2_897_866, 2_598_693),
    (Spanish, "lucy", "lucia", 13_365_715, 18_145_507), // Lucía
    (Spanish, "luke", "lucas", 4_927_045, 12_325_000),
    (Spanish, "margaret", "margarita", 4_963_612, 6_760_124),
    (Spanish, "mark", "marcos", 13_610_143, 6_757_805),
    (Spanish, "mary", "maria", 734_578, 18_088_640), // María
    (Spanish, "michael", "miguel", 4_927_524, 15_620_295),
    (Spanish, "nicholas", "nicolas", 42_771, 18_066_632), // Nicolás
    (Spanish, "paul", "pablo", 4_925_623, 2_045_138),
    (Spanish, "peter", "pedro", 2_793_400, 15_897_419),
    (Spanish, "philip", "felipe", 827_311, 15_727_141),
    (Spanish, "raymond", "ramon", 2_127_728, 18_218_536), // Ramón
    (Spanish, "richard", "ricardo", 1_249_148, 15_720_871),
    (Spanish, "robert", "roberto", 4_927_937, 15_905_580),
    (Spanish, "rose", "rosa", 3_585_338, 1_640_276),
    (Spanish, "stephen", "esteban", 4_927_100, 17_496_543),
    (Spanish, "theresa", "teresa", 18_192_718, 2_793_617),
    (Spanish, "vincent", "vicente", 4_928_254, 16_741_111),
    (Spanish, "william", "guillermo", 12_344_159, 15_630_581),
    (Italian, "agnes", "agnese", 394_431, 15_622_784),
    (Italian, "albert", "alberto", 577_011, 16_799_105),
    (Italian, "alexander", "alessandro", 923, 17_501_723),
    (Italian, "alfred", "alfredo", 3_480_335, 645_734),
    (Italian, "andrew", "andrea", 18_042_461, 18_177_306),
    (Italian, "anne", "anna", 564_684, 666_578),
    (Italian, "anthony", "antonio", 12_241_622, 7_141_520),
    (Italian, "catherine", "caterina", 2_218_095, 1_050_684),
    (Italian, "charles", "carlo", 2_958_359, 4_205_426),
    (Italian, "edward", "edoardo", 278_835, 16_275_627),
    (Italian, "elizabeth", "elisabetta", 385_468, 1_330_587),
    (Italian, "francis", "francesco", 1_441_346, 2_268_455),
    (Italian, "frederick", "federico", 3_273_004, 17_539_144),
    (Italian, "george", "giorgio", 15_921_732, 12_900_074),
    (Italian, "helen", "elena", 13_376_892, 1_209_486),
    (Italian, "henry", "enrico", 1_158_477, 16_908_530),
    (Italian, "james", "giacomo", 677_191, 18_020_485),
    (Italian, "jane", "giovanna", 1_682_564, 3_806_969),
    (Italian, "john", "giovanni", 4_925_477, 1_158_906),
    (Italian, "joseph", "giuseppe", 471_788, 15_720_844),
    (Italian, "laurence", "lorenzo", 18_325_151, 4_267_021),
    (Italian, "lawrence", "lorenzo", 15_635_788, 4_267_021),
    (Italian, "louis", "luigi", 2_897_866, 4_245_067),
    (Italian, "lucy", "lucia", 13_365_715, 1_160_640),
    (Italian, "luke", "luca", 4_927_045, 12_795_232),
    (Italian, "margaret", "margherita", 4_963_612, 12_900_937),
    (Italian, "mark", "marco", 13_610_143, 17_520_955),
    (Italian, "mary", "maria", 734_578, 325_872),
    (Italian, "michael", "michele", 4_927_524, 18_620_536),
    (Italian, "paul", "paolo", 4_925_623, 15_731_774),
    (Italian, "peter", "pietro", 2_793_400, 15_897_583),
    (Italian, "philip", "filippo", 827_311, 15_727_164),
    (Italian, "richard", "riccardo", 1_249_148, 15_720_880),
    (Italian, "robert", "roberto", 4_927_937, 15_905_580),
    (Italian, "rose", "rosa", 3_585_338, 1_640_276),
    (Italian, "stephen", "stefano", 4_927_100, 650_375),
    (Italian, "vincent", "vincenzo", 4_928_254, 16_741_113),
    (Italian, "william", "guglielmo", 12_344_159, 1_553_386),
    (Portuguese, "alexander", "alexandre", 923, 16_002_466),
    (Portuguese, "andrew", "andre", 18_042_461, 6_298_851), // André
    (Portuguese, "anne", "ana", 564_684, 482_671),
    (Portuguese, "anthony", "antonio", 12_241_622, 19_801_054), // António
    (Portuguese, "catherine", "catarina", 2_218_095, 17_597_434),
    (Portuguese, "charles", "carlos", 2_958_359, 364_753),
    (Portuguese, "edward", "eduardo", 278_835, 18_130_894),
    (Portuguese, "elizabeth", "isabel", 385_468, 4_218_918),
    (Portuguese, "francis", "francisco", 1_441_346, 7_201_446),
    (Portuguese, "george", "jorge", 15_921_732, 14_346_236),
    (Portuguese, "helen", "helena", 13_376_892, 1_035_239),
    (Portuguese, "henry", "henrique", 1_158_477, 1_606_369),
    (Portuguese, "john", "joao", 4_925_477, 16_916_120), // João
    (Portuguese, "joseph", "jose", 471_788, 2_190_619),  // José
    (Portuguese, "lawrence", "lourenco", 15_635_788, 21_285_781), // Lourenço
    (Portuguese, "louis", "luis", 2_897_866, 19_801_238), // Luís
    (Portuguese, "lucy", "lucia", 13_365_715, 6_711_435), // Lúcia
    (Portuguese, "luke", "lucas", 4_927_045, 12_325_000),
    (Portuguese, "margaret", "margarida", 4_963_612, 6_760_116),
    (Portuguese, "mark", "marcos", 13_610_143, 6_757_805),
    (Portuguese, "mary", "maria", 734_578, 325_872),
    (Portuguese, "maurice", "mauricio", 1_472_321, 18_324_355), // Maurício
    (Portuguese, "michael", "miguel", 4_927_524, 15_620_295),
    (Portuguese, "paul", "paulo", 4_925_623, 18_385_147),
    (Portuguese, "peter", "pedro", 2_793_400, 15_897_419),
    (Portuguese, "philip", "filipe", 827_311, 1_413_630),
    (Portuguese, "stephen", "estevao", 4_927_100, 1_370_812), // Estêvão
    (Portuguese, "thomas", "tomas", 16_428_906, 19_888_139),  // Tomás
    (Portuguese, "william", "guilherme", 12_344_159, 1_310_869),
    (Polish, "agnes", "agnieszka", 394_431, 16_161_911),
    (Polish, "alexander", "aleksander", 923, 17_520_844),
    (Polish, "andrew", "andrzej", 18_042_461, 14_941_830),
    (Polish, "anne", "anna", 564_684, 666_578),
    (Polish, "anthony", "antoni", 12_241_622, 17_480_899),
    (Polish, "catherine", "katarzyna", 2_218_095, 17_318_005),
    (Polish, "charles", "karol", 2_958_359, 1_446_906),
    (Polish, "christopher", "krzysztof", 1_084_472, 15_041_096),
    (Polish, "elizabeth", "elzbieta", 385_468, 1_334_508), // Elżbieta
    (Polish, "eve", "ewa", 2_693_525, 3_061_675),
    (Polish, "francis", "franciszek", 1_441_346, 15_207_702),
    (Polish, "george", "jerzy", 15_921_732, 17_536_409),
    (Polish, "helen", "helena", 13_376_892, 1_035_239),
    (Polish, "henry", "henryk", 1_158_477, 13_584_864),
    (Polish, "james", "jakub", 677_191, 1_679_656),
    (Polish, "joan", "joanna", 18_219_684, 4_248_351),
    (Polish, "john", "jan", 4_925_477, 12_173_670),
    (Polish, "joseph", "jozef", 471_788, 19_688_659), // Józef
    (Polish, "lawrence", "wawrzyniec", 15_635_788, 15_635_216),
    (Polish, "louis", "ludwik", 2_897_866, 14_624_930),
    (Polish, "luke", "lukasz", 4_927_045, 19_816_594), // Łukasz
    (Polish, "margaret", "malgorzata", 4_963_612, 15_891_793), // Małgorzata
    (Polish, "mark", "marek", 13_610_143, 17_520_946),
    (Polish, "martin", "marcin", 18_002_399, 6_757_191),
    (Polish, "mary", "maria", 734_578, 325_872),
    (Polish, "michael", "michal", 4_927_524, 6_835_978), // Michał
    (Polish, "nicholas", "mikolaj", 42_771, 19_692_516), // Mikołaj
    (Polish, "paul", "pawel", 4_925_623, 19_816_823),    // Paweł
    (Polish, "peter", "piotr", 2_793_400, 15_897_269),
    (Polish, "philip", "filip", 827_311, 998_338),
    (Polish, "sophia", "zofia", 2_302_787, 18_201_538),
    (Polish, "stephen", "stefan", 4_927_100, 4_927_128),
    (Polish, "stephen", "szczepan", 4_927_100, 17_496_811),
    (Polish, "thomas", "tomasz", 16_428_906, 17_644_435),
    (Polish, "william", "wilhelm", 12_344_159, 11_027_623),
];

/// The languages in which two given names are one name, English among them; none when the list does not join them. Both are
/// folded and transliterated (`normalize`), and the order does not matter.
#[must_use]
pub fn one_name_in(a: &str, b: &str) -> NameLanguages {
    FORMS
        .iter()
        .filter(|(_, english, other, _, _)| {
            (a == *english && b == *other) || (a == *other && b == *english)
        })
        .fold(NameLanguages::default(), |all, (language, ..)| {
            all.and(NameLanguages(language.bit()))
                .and(NameLanguages(NameLanguage::English.bit()))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::normalize::{fold_name, transliterate};
    use std::collections::HashSet;

    #[test]
    fn every_row_is_in_the_letters_names_are_compared_in_and_says_where_it_is_from() {
        let mut seen = HashSet::new();
        for (language, english, other, a, b) in FORMS {
            for name in [english, other] {
                assert_eq!(&transliterate(&fold_name(name)), name);
            }
            assert_ne!(english, other);
            assert_ne!(*language, NameLanguage::English);
            assert!(*a > 0 && *b > 0 && a != b, "{other}");
            assert!(
                seen.insert((language.bit(), english, other)),
                "{other} twice"
            );
        }
        for language in NameLanguage::ALL.into_iter().skip(1) {
            assert!(FORMS.iter().any(|(l, ..)| *l == language), "{language:?}");
        }
    }

    #[test]
    fn the_languages_are_a_list_of_codes_in_json() {
        let both = one_name_in("lorenzo", "lawrence");
        assert_eq!(
            both.iter().collect::<Vec<_>>(),
            [
                NameLanguage::English,
                NameLanguage::Spanish,
                NameLanguage::Italian
            ]
        );
        let json = serde_json::to_string(&both).unwrap();
        assert_eq!(json, r#"["en","es","it"]"#);
        assert_eq!(serde_json::from_str::<NameLanguages>(&json).unwrap(), both);
    }
}
