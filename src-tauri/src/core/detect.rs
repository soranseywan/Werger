/// Fast, zero-allocation local language heuristic.
/// Used to predict the smart dual-mode translation direction in <1µs
/// so most requests finish in a single network round-trip.
pub fn detect_lang_hint(text: &str) -> Option<&'static str> {
    let mut arabic_script = 0usize;
    let mut sorani_specific = 0usize;
    let mut persian_shared = 0usize;
    let mut arabic_specific = 0usize;

    let mut latin_script = 0usize;
    let mut kurmanji_specific = 0usize;
    let mut turkish_specific = 0usize;
    let mut shared_ku_tr = 0usize;

    let mut cyrillic_script = 0usize;
    let mut cjk_script = 0usize;
    let mut hiragana_katakana = 0usize;
    let mut hangul = 0usize;
    let mut devanagari = 0usize;

    for ch in text.chars() {
        let code = ch as u32;

        // Kurdish Sorani exclusive letters (not standard Persian or Arabic)
        if matches!(ch, 'ڕ' | 'ڵ' | 'ێ' | 'ۆ' | 'ە' | 'ڤ') {
            sorani_specific += 1;
            arabic_script += 1;
            continue;
        }
        // Persian / shared Perso-Arabic letters
        if matches!(ch, 'پ' | 'چ' | 'ژ' | 'گ' | 'ی' | 'ک') {
            persian_shared += 1;
            arabic_script += 1;
            continue;
        }
        // Arabic-specific letters
        if matches!(ch, 'ي' | 'ك' | 'ة' | 'ى' | 'أ' | 'إ' | 'آ') {
            if ch != 'آ' {
                arabic_specific += 1;
            }
            arabic_script += 1;
            continue;
        }
        // General Arabic Unicode blocks
        if (0x0600..=0x06FF).contains(&code)
            || (0x0750..=0x077F).contains(&code)
            || (0xFB50..=0xFDFF).contains(&code)
            || (0xFE70..=0xFEFF).contains(&code)
        {
            arabic_script += 1;
            continue;
        }

        // Kurdish Kurmanji circumflex vowels
        if matches!(ch, 'ê' | 'î' | 'û' | 'Ê' | 'Î' | 'Û') {
            kurmanji_specific += 1;
            latin_script += 1;
            continue;
        }
        // Turkish-exclusive letters
        if matches!(ch, 'ğ' | 'Ğ' | 'ı' | 'İ' | 'ö' | 'Ö' | 'ü' | 'Ü') {
            turkish_specific += 1;
            latin_script += 1;
            continue;
        }
        if matches!(ch, 'ş' | 'Ş' | 'ç' | 'Ç') {
            shared_ku_tr += 1;
            latin_script += 1;
            continue;
        }

        if ch.is_ascii_alphabetic() {
            latin_script += 1;
        } else if (0x0400..=0x04FF).contains(&code) {
            cyrillic_script += 1;
        } else if (0x3040..=0x30FF).contains(&code) {
            hiragana_katakana += 1;
        } else if (0xAC00..=0xD7AF).contains(&code) {
            hangul += 1;
        } else if (0x4E00..=0x9FFF).contains(&code) {
            cjk_script += 1;
        } else if (0x0900..=0x097F).contains(&code) {
            devanagari += 1;
        }
    }

    if arabic_script > 0 && arabic_script >= latin_script {
        if sorani_specific > 0 {
            return Some("ckb");
        }
        if persian_shared > 0 && arabic_specific == 0 {
            return Some("fa");
        }
        if arabic_specific > persian_shared {
            return Some("ar");
        }
        // Default Arabic-script fallback when user's native lang is Persian/Sorani
        return Some("fa");
    }

    if hiragana_katakana > 0 {
        return Some("ja");
    }
    if hangul > 0 {
        return Some("ko");
    }
    if cjk_script > 0 {
        return Some("zh-CN");
    }
    if cyrillic_script > latin_script {
        return Some("ru");
    }
    if devanagari > 0 {
        return Some("hi");
    }

    if latin_script > 0 {
        if kurmanji_specific > 0 && turkish_specific == 0 {
            return Some("ku");
        }
        if turkish_specific > 0 && kurmanji_specific == 0 {
            return Some("tr");
        }
        if shared_ku_tr > 0 && kurmanji_specific > 0 {
            return Some("ku");
        }
        return Some("en");
    }

    None
}

/// Returns true if the text is predominantly right-to-left script.
pub fn is_text_rtl(text: &str) -> bool {
    let mut rtl = 0usize;
    let mut ltr = 0usize;
    for ch in text.chars() {
        let code = ch as u32;
        if (0x0590..=0x08FF).contains(&code)
            || (0xFB1D..=0xFDFF).contains(&code)
            || (0xFE70..=0xFEFF).contains(&code)
        {
            rtl += 1;
        } else if ch.is_alphabetic() {
            ltr += 1;
        }
    }
    rtl > ltr
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_sorani_persian_arabic_kurmanji() {
        assert_eq!(detect_lang_hint("سڵاو چۆنیت؟ ئەمڕۆ باشم"), Some("ckb"));
        assert_eq!(detect_lang_hint("سلام خوبی؟ می‌خوام یه ایمیل بنویسم"), Some("fa"));
        assert_eq!(detect_lang_hint("مرحبا كيف حالك اليوم؟"), Some("ar"));
        assert_eq!(detect_lang_hint("Silav, tu çawa yî? Ez baş im"), Some("ku"));
        assert_eq!(detect_lang_hint("Merhaba, nasılsın? Bugün iyiyim"), Some("tr"));
        assert_eq!(detect_lang_hint("Hello, how are you today?"), Some("en"));
        assert_eq!(detect_lang_hint("Привет, как дела?"), Some("ru"));
        assert_eq!(detect_lang_hint("こんにちは"), Some("ja"));
        assert_eq!(detect_lang_hint("你好世界"), Some("zh-CN"));
    }

    #[test]
    fn detects_text_direction() {
        assert!(is_text_rtl("سڵاو هاوڕێ"));
        assert!(is_text_rtl("این یک متن فارسی است"));
        assert!(!is_text_rtl("Silav heval"));
        assert!(!is_text_rtl("Quick brown fox"));
    }
}
