//! Wort-Kodierung der IDM-Register. Pur, ohne I/O.
//!
//! Entspricht `src/modbus_client.py` (`_registers_to_float`, `_float_to_registers`,
//! `_word_to_int`, `_int_to_word`).

/// IDM Navigator sendet das LOW-Word zuerst: regs = [lo, hi].
pub fn words_to_f32(lo: u16, hi: u16) -> f32 {
    f32::from_bits(((hi as u32) << 16) | lo as u32)
}

/// Gegenstück zu [`words_to_f32`]: liefert `[lo, hi]`.
pub fn f32_to_words(v: f32) -> [u16; 2] {
    let b = v.to_bits();
    [(b & 0xFFFF) as u16, (b >> 16) as u16]
}

/// Zweierkomplement — entspricht Pythons `value - 0x10000 if value >= 0x8000`.
pub fn word_to_i16(w: u16) -> i16 {
    w as i16
}

pub fn i16_to_word(v: i16) -> u16 {
    v as u16
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn known_vector_pins_word_order() {
        // 19.6f32 == 0x419C_CCCD → Low-Word zuerst
        assert_eq!(f32_to_words(19.6), [0xCCCD, 0x419C]);
        assert_eq!(words_to_f32(0xCCCD, 0x419C), 19.6);
    }

    #[test]
    fn golden_vectors_from_csv() {
        // Echte Gerätewerte aus logs/wp_2026-04.csv
        for v in [9.394_f32, 48.918, 38082.875, 23.312, 0.55] {
            let [lo, hi] = f32_to_words(v);
            assert_eq!(words_to_f32(lo, hi), v, "roundtrip {v}");
        }
        // energie_heizen ist exakt darstellbar: 38082.875 == 0x4714_C2E0
        assert_eq!(f32_to_words(38082.875), [0xC2E0, 0x4714]);
    }

    #[test]
    fn signed_int_bivalenzpunkt() {
        assert_eq!(word_to_i16(0xFFF6), -10);
        assert_eq!(i16_to_word(-10), 0xFFF6);
        assert_eq!(word_to_i16(0x7FFF), 32767);
        assert_eq!(word_to_i16(0x8000), -32768);
        assert_eq!(word_to_i16(5), 5);
    }

    proptest! {
        #[test]
        fn roundtrip_all_finite_f32(bits in any::<u32>()) {
            let v = f32::from_bits(bits);
            prop_assume!(v.is_finite());
            let [lo, hi] = f32_to_words(v);
            prop_assert_eq!(words_to_f32(lo, hi).to_bits(), v.to_bits());
        }

        #[test]
        fn roundtrip_i16(v in any::<i16>()) {
            prop_assert_eq!(word_to_i16(i16_to_word(v)), v);
        }
    }
}
