use crate::Error;
use std::fmt;

macro_rules! impl_enum_conversions {
    ($Enum:ident, $( ($Variant:ident, $idx:expr, $name:expr) ),+ $(,)?) => {
        impl $Enum {
            pub fn to_index(self) -> u8 { match self { $( Self::$Variant => $idx, )+ } }
            pub fn name(self) -> &'static str { match self { $( Self::$Variant => $name, )+ } }
        }
        impl fmt::Display for $Enum {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.name())
            }
        }
        impl TryFrom<u8> for $Enum {
            type Error = Error;
            fn try_from(v: u8) -> Result<Self, Error> {
                match v { $( $idx => Ok(Self::$Variant), )+ _ => Err(Error::UnknownVariant { value: v.to_string() }) }
            }
        }
        impl TryFrom<&str> for $Enum {
            type Error = Error;
            fn try_from(s: &str) -> Result<Self, Error> {
                let lower = s.to_lowercase();
                match lower.as_str() {
                    $( x if x == $name.to_lowercase() => Ok(Self::$Variant), )+
                    _ => Err(Error::UnknownVariant { value: s.to_string() }),
                }
            }
        }
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmpModel { Clean, Crunch, Lead, BritHi, Modern, Bass, Aco, Flat }

impl_enum_conversions!(AmpModel,
    (Clean,  0, "Clean"),
    (Crunch, 1, "Crunch"),
    (Lead,   2, "Lead"),
    (BritHi, 3, "BritHi"),
    (Modern, 4, "Modern"),
    (Bass,   5, "Bass"),
    (Aco,    6, "Aco"),
    (Flat,   7, "Flat"),
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CabModel { Us4x12, Us2x12, Brit4x12, Brit2x12, Cab1x12, Cab4x10, None }

impl_enum_conversions!(CabModel,
    (Us4x12,   0, "US4x12"),
    (Us2x12,   1, "US2x12"),
    (Brit4x12, 2, "Brit4x12"),
    (Brit2x12, 3, "Brit2x12"),
    (Cab1x12,  4, "1x12"),
    (Cab4x10,  5, "4x10"),
    (None,     6, "None"),
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompressorKind { Stomp, Rack }

impl_enum_conversions!(CompressorKind,
    (Stomp, 0, "Stomp"),
    (Rack,  1, "Rack"),
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModulationKind { Chorus, Flanger, Tremelo, Phaser }

impl_enum_conversions!(ModulationKind,
    (Chorus,  0, "Chorus"),
    (Flanger, 1, "Flanger"),
    (Tremelo, 2, "Tremelo"),
    (Phaser,  3, "Phaser"),
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReverbKind { Hall, Room, Plate, Spring }

impl_enum_conversions!(ReverbKind,
    (Hall,   0, "Hall"),
    (Room,   1, "Room"),
    (Plate,  2, "Plate"),
    (Spring, 3, "Spring"),
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompressorRatio { R1_1, R1_4, R1_8, R1_12, R1_20, R1Inf }

impl_enum_conversions!(CompressorRatio,
    (R1_1,  0, "1:1"),
    (R1_4,  1, "1:4"),
    (R1_8,  2, "1:8"),
    (R1_12, 3, "1:12"),
    (R1_20, 4, "1:20"),
    (R1Inf, 5, "1:inf"),
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompressorKnee { Soft, Medium, Hard }

impl_enum_conversions!(CompressorKnee,
    (Soft,   0, "Soft"),
    (Medium, 1, "Medium"),
    (Hard,   2, "Hard"),
);

/// Which physical THR model sent the heartbeat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThrModel { Thr5, Thr10, Thr10X, Thr10C, Thr5A }

impl_enum_conversions!(ThrModel,
    (Thr5,   0x30, "THR5"),
    (Thr10,  0x31, "THR10"),
    (Thr10X, 0x32, "THR10X"),
    (Thr10C, 0x33, "THR10C"),
    (Thr5A,  0x34, "THR5A"),
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amp_model_roundtrip() {
        for idx in 0u8..8 {
            let m = AmpModel::try_from(idx).unwrap();
            assert_eq!(m.to_index(), idx);
            let from_str = AmpModel::try_from(m.name()).unwrap();
            assert_eq!(from_str, m);
        }
    }

    #[test]
    fn cab_none_is_index_6() {
        assert_eq!(CabModel::None.to_index(), 6);
        assert_eq!(CabModel::try_from("none").unwrap(), CabModel::None);
    }

    #[test]
    fn unknown_variant_errors() {
        assert!(AmpModel::try_from(99u8).is_err());
        assert!(AmpModel::try_from("xyz").is_err());
    }

    #[test]
    fn ratio_display() {
        assert_eq!(CompressorRatio::R1Inf.to_string(), "1:inf");
        assert_eq!(CompressorRatio::try_from("1:inf").unwrap(), CompressorRatio::R1Inf);
    }
}
