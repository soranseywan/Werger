use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageInfo {
    pub code: &'static str,
    pub name_en: &'static str,
    pub name_native: &'static str,
    pub name_fa: &'static str,
    pub rtl: bool,
}

/// Comprehensive catalog of Google Translate / AI supported languages (115+ languages).
/// Top 4 are the primary user languages: Persian (`fa`), English (`en`),
/// Kurdish Sorani (`ckb`), and Kurdish Kurmanji (`ku`).
pub const SUPPORTED_LANGUAGES: &[LanguageInfo] = &[
    LanguageInfo { code: "fa", name_en: "Persian", name_native: "فارسی", name_fa: "فارسی", rtl: true },
    LanguageInfo { code: "en", name_en: "English", name_native: "English", name_fa: "انگلیسی", rtl: false },
    LanguageInfo { code: "ckb", name_en: "Kurdish (Sorani)", name_native: "کوردی (سۆرانی)", name_fa: "کوردی (سورانی)", rtl: true },
    LanguageInfo { code: "ku", name_en: "Kurdish (Kurmanji)", name_native: "Kurdî (Kurmancî)", name_fa: "کوردی (کورمانجی)", rtl: false },
    LanguageInfo { code: "ar", name_en: "Arabic", name_native: "العربية", name_fa: "عربی", rtl: true },
    LanguageInfo { code: "tr", name_en: "Turkish", name_native: "Türkçe", name_fa: "ترکی استانبولی", rtl: false },
    LanguageInfo { code: "az", name_en: "Azerbaijani", name_native: "Azərbaycanca", name_fa: "آذربایجانی", rtl: false },
    LanguageInfo { code: "de", name_en: "German", name_native: "Deutsch", name_fa: "آلمانی", rtl: false },
    LanguageInfo { code: "fr", name_en: "French", name_native: "Français", name_fa: "فرانسوی", rtl: false },
    LanguageInfo { code: "es", name_en: "Spanish", name_native: "Español", name_fa: "اسپانیایی", rtl: false },
    LanguageInfo { code: "it", name_en: "Italian", name_native: "Italiano", name_fa: "ایتالیایی", rtl: false },
    LanguageInfo { code: "pt", name_en: "Portuguese", name_native: "Português", name_fa: "پرتغالی", rtl: false },
    LanguageInfo { code: "ru", name_en: "Russian", name_native: "Русский", name_fa: "روسی", rtl: false },
    LanguageInfo { code: "zh-CN", name_en: "Chinese (Simplified)", name_native: "简体中文", name_fa: "چینی (ساده‌شده)", rtl: false },
    LanguageInfo { code: "zh-TW", name_en: "Chinese (Traditional)", name_native: "繁體中文", name_fa: "چینی (سنتی)", rtl: false },
    LanguageInfo { code: "ja", name_en: "Japanese", name_native: "日本語", name_fa: "ژاپنی", rtl: false },
    LanguageInfo { code: "ko", name_en: "Korean", name_native: "한국어", name_fa: "کره‌ای", rtl: false },
    LanguageInfo { code: "af", name_en: "Afrikaans", name_native: "Afrikaans", name_fa: "آفریکانس", rtl: false },
    LanguageInfo { code: "sq", name_en: "Albanian", name_native: "Shqip", name_fa: "آلبانیایی", rtl: false },
    LanguageInfo { code: "am", name_en: "Amharic", name_native: "አማርኛ", name_fa: "آمهری", rtl: false },
    LanguageInfo { code: "hy", name_en: "Armenian", name_native: "Հայերեն", name_fa: "ارمنی", rtl: false },
    LanguageInfo { code: "as", name_en: "Assamese", name_native: "অসমীয়া", name_fa: "آسامی", rtl: false },
    LanguageInfo { code: "eu", name_en: "Basque", name_native: "Euskara", name_fa: "باسکی", rtl: false },
    LanguageInfo { code: "be", name_en: "Belarusian", name_native: "Беларуская", name_fa: "بلاروسی", rtl: false },
    LanguageInfo { code: "bn", name_en: "Bengali", name_native: "বাংলা", name_fa: "بنگالی", rtl: false },
    LanguageInfo { code: "bs", name_en: "Bosnian", name_native: "Bosanski", name_fa: "بوسنیایی", rtl: false },
    LanguageInfo { code: "bg", name_en: "Bulgarian", name_native: "Български", name_fa: "بلغاری", rtl: false },
    LanguageInfo { code: "ca", name_en: "Catalan", name_native: "Català", name_fa: "کاتالان", rtl: false },
    LanguageInfo { code: "ceb", name_en: "Cebuano", name_native: "Cebuano", name_fa: "سبوانو", rtl: false },
    LanguageInfo { code: "ny", name_en: "Chichewa", name_native: "Chichewa", name_fa: "چیچوا", rtl: false },
    LanguageInfo { code: "co", name_en: "Corsican", name_native: "Corsu", name_fa: "کورسی", rtl: false },
    LanguageInfo { code: "hr", name_en: "Croatian", name_native: "Hrvatski", name_fa: "کرواتی", rtl: false },
    LanguageInfo { code: "cs", name_en: "Czech", name_native: "Čeština", name_fa: "چکی", rtl: false },
    LanguageInfo { code: "da", name_en: "Danish", name_native: "Dansk", name_fa: "دانمارکی", rtl: false },
    LanguageInfo { code: "dv", name_en: "Dhivehi", name_native: "ދިވެހި", name_fa: "دیوهی", rtl: true },
    LanguageInfo { code: "nl", name_en: "Dutch", name_native: "Nederlands", name_fa: "هلندی", rtl: false },
    LanguageInfo { code: "eo", name_en: "Esperanto", name_native: "Esperanto", name_fa: "اسپرانتو", rtl: false },
    LanguageInfo { code: "et", name_en: "Estonian", name_native: "Eesti", name_fa: "استونیایی", rtl: false },
    LanguageInfo { code: "tl", name_en: "Filipino", name_native: "Filipino", name_fa: "فیلیپینی", rtl: false },
    LanguageInfo { code: "fi", name_en: "Finnish", name_native: "Suomi", name_fa: "فنلاندی", rtl: false },
    LanguageInfo { code: "fy", name_en: "Frisian", name_native: "Frysk", name_fa: "فریزی", rtl: false },
    LanguageInfo { code: "gl", name_en: "Galician", name_native: "Galego", name_fa: "گالیسیایی", rtl: false },
    LanguageInfo { code: "ka", name_en: "Georgian", name_native: "ქართული", name_fa: "گرجی", rtl: false },
    LanguageInfo { code: "el", name_en: "Greek", name_native: "Ελληνικά", name_fa: "یونانی", rtl: false },
    LanguageInfo { code: "gu", name_en: "Gujarati", name_native: "ગુજરાતી", name_fa: "گجراتی", rtl: false },
    LanguageInfo { code: "ht", name_en: "Haitian Creole", name_native: "Kreyòl ayisyen", name_fa: "کرئول هائیتی", rtl: false },
    LanguageInfo { code: "ha", name_en: "Hausa", name_native: "Hausa", name_fa: "هائوسا", rtl: false },
    LanguageInfo { code: "haw", name_en: "Hawaiian", name_native: "ʻŌlelo Hawaiʻi", name_fa: "هاوایی", rtl: false },
    LanguageInfo { code: "he", name_en: "Hebrew", name_native: "עברית", name_fa: "عبری", rtl: true },
    LanguageInfo { code: "hi", name_en: "Hindi", name_native: "हिन्दी", name_fa: "هندی", rtl: false },
    LanguageInfo { code: "hmn", name_en: "Hmong", name_native: "Hmoob", name_fa: "همونگ", rtl: false },
    LanguageInfo { code: "hu", name_en: "Hungarian", name_native: "Magyar", name_fa: "مجاری", rtl: false },
    LanguageInfo { code: "is", name_en: "Icelandic", name_native: "Íslenska", name_fa: "ایسلندی", rtl: false },
    LanguageInfo { code: "ig", name_en: "Igbo", name_native: "Igbo", name_fa: "ایگبو", rtl: false },
    LanguageInfo { code: "id", name_en: "Indonesian", name_native: "Bahasa Indonesia", name_fa: "اندونزیایی", rtl: false },
    LanguageInfo { code: "ga", name_en: "Irish", name_native: "Gaeilge", name_fa: "ایرلندی", rtl: false },
    LanguageInfo { code: "jw", name_en: "Javanese", name_native: "Basa Jawa", name_fa: "جاوه‌ای", rtl: false },
    LanguageInfo { code: "kn", name_en: "Kannada", name_native: "ಕನ್ನಡ", name_fa: "کانادا", rtl: false },
    LanguageInfo { code: "kk", name_en: "Kazakh", name_native: "Қазақ", name_fa: "قزاقی", rtl: false },
    LanguageInfo { code: "km", name_en: "Khmer", name_native: "ខ្មែរ", name_fa: "خمری", rtl: false },
    LanguageInfo { code: "rw", name_en: "Kinyarwanda", name_native: "Kinyarwanda", name_fa: "کینیارواندا", rtl: false },
    LanguageInfo { code: "ky", name_en: "Kyrgyz", name_native: "Кыргызча", name_fa: "قرقیزی", rtl: false },
    LanguageInfo { code: "lo", name_en: "Lao", name_native: "ລາວ", name_fa: "لائوسی", rtl: false },
    LanguageInfo { code: "la", name_en: "Latin", name_native: "Latina", name_fa: "لاتین", rtl: false },
    LanguageInfo { code: "lv", name_en: "Latvian", name_native: "Latviešu", name_fa: "لتونیایی", rtl: false },
    LanguageInfo { code: "lt", name_en: "Lithuanian", name_native: "Lietuvių", name_fa: "لیتوانیایی", rtl: false },
    LanguageInfo { code: "lb", name_en: "Luxembourgish", name_native: "Lëtzebuergesch", name_fa: "لوکزامبورگی", rtl: false },
    LanguageInfo { code: "mk", name_en: "Macedonian", name_native: "Македонски", name_fa: "مقدونی", rtl: false },
    LanguageInfo { code: "mg", name_en: "Malagasy", name_native: "Malagasy", name_fa: "مالاگاسی", rtl: false },
    LanguageInfo { code: "ms", name_en: "Malay", name_native: "Bahasa Melayu", name_fa: "مالایی", rtl: false },
    LanguageInfo { code: "ml", name_en: "Malayalam", name_native: "മലയാളം", name_fa: "مالایالامی", rtl: false },
    LanguageInfo { code: "mt", name_en: "Maltese", name_native: "Malti", name_fa: "مالتی", rtl: false },
    LanguageInfo { code: "mi", name_en: "Maori", name_native: "Māori", name_fa: "مائوری", rtl: false },
    LanguageInfo { code: "mr", name_en: "Marathi", name_native: "मराठी", name_fa: "مراتی", rtl: false },
    LanguageInfo { code: "mn", name_en: "Mongolian", name_native: "Монгол", name_fa: "مغولی", rtl: false },
    LanguageInfo { code: "my", name_en: "Myanmar (Burmese)", name_native: "မြန်မာ", name_fa: "برمه‌ای", rtl: false },
    LanguageInfo { code: "ne", name_en: "Nepali", name_native: "नेपाली", name_fa: "نپالی", rtl: false },
    LanguageInfo { code: "no", name_en: "Norwegian", name_native: "Norsk", name_fa: "نروژی", rtl: false },
    LanguageInfo { code: "or", name_en: "Odia (Oriya)", name_native: "ଓଡ଼ିଆ", name_fa: "اودیا", rtl: false },
    LanguageInfo { code: "ps", name_en: "Pashto", name_native: "پښتو", name_fa: "پشتو", rtl: true },
    LanguageInfo { code: "pl", name_en: "Polish", name_native: "Polski", name_fa: "لهستانی", rtl: false },
    LanguageInfo { code: "pa", name_en: "Punjabi", name_native: "ਪੰਜਾਬੀ", name_fa: "پنجابی", rtl: false },
    LanguageInfo { code: "ro", name_en: "Romanian", name_native: "Română", name_fa: "رومانیایی", rtl: false },
    LanguageInfo { code: "sm", name_en: "Samoan", name_native: "Gagana Samoa", name_fa: "ساموایی", rtl: false },
    LanguageInfo { code: "gd", name_en: "Scots Gaelic", name_native: "Gàidhlig", name_fa: "گیلی اسکاتلندی", rtl: false },
    LanguageInfo { code: "sr", name_en: "Serbian", name_native: "Српски", name_fa: "صربی", rtl: false },
    LanguageInfo { code: "st", name_en: "Sesotho", name_native: "Sesotho", name_fa: "سسوتو", rtl: false },
    LanguageInfo { code: "sn", name_en: "Shona", name_native: "Shona", name_fa: "شونا", rtl: false },
    LanguageInfo { code: "sd", name_en: "Sindhi", name_native: "سنڌي", name_fa: "سندی", rtl: true },
    LanguageInfo { code: "si", name_en: "Sinhala", name_native: "සිංහල", name_fa: "سینهالی", rtl: false },
    LanguageInfo { code: "sk", name_en: "Slovak", name_native: "Slovenčina", name_fa: "اسلواکی", rtl: false },
    LanguageInfo { code: "sl", name_en: "Slovenian", name_native: "Slovenščina", name_fa: "اسلوونیایی", rtl: false },
    LanguageInfo { code: "so", name_en: "Somali", name_native: "Soomaali", name_fa: "سومالیایی", rtl: false },
    LanguageInfo { code: "su", name_en: "Sundanese", name_native: "Basa Sunda", name_fa: "سوندایی", rtl: false },
    LanguageInfo { code: "sw", name_en: "Swahili", name_native: "Kiswahili", name_fa: "سواحیلی", rtl: false },
    LanguageInfo { code: "sv", name_en: "Swedish", name_native: "Svenska", name_fa: "سوئدی", rtl: false },
    LanguageInfo { code: "tg", name_en: "Tajik", name_native: "Тоҷикӣ", name_fa: "تاجیکی", rtl: false },
    LanguageInfo { code: "ta", name_en: "Tamil", name_native: "தமிழ்", name_fa: "تامیلی", rtl: false },
    LanguageInfo { code: "tt", name_en: "Tatar", name_native: "Татар", name_fa: "تاتاری", rtl: false },
    LanguageInfo { code: "te", name_en: "Telugu", name_native: "తెలుగు", name_fa: "تلوگو", rtl: false },
    LanguageInfo { code: "th", name_en: "Thai", name_native: "ไทย", name_fa: "تایلندی", rtl: false },
    LanguageInfo { code: "tk", name_en: "Turkmen", name_native: "Türkmençe", name_fa: "ترکمنی", rtl: false },
    LanguageInfo { code: "uk", name_en: "Ukrainian", name_native: "Українська", name_fa: "اوکراینی", rtl: false },
    LanguageInfo { code: "ur", name_en: "Urdu", name_native: "اردو", name_fa: "اردو", rtl: true },
    LanguageInfo { code: "ug", name_en: "Uyghur", name_native: "ئۇيغۇرچە", name_fa: "اویغوری", rtl: true },
    LanguageInfo { code: "uz", name_en: "Uzbek", name_native: "Oʻzbekcha", name_fa: "ازبکی", rtl: false },
    LanguageInfo { code: "vi", name_en: "Vietnamese", name_native: "Tiếng Việt", name_fa: "ویتنامی", rtl: false },
    LanguageInfo { code: "cy", name_en: "Welsh", name_native: "Cymraeg", name_fa: "ولزی", rtl: false },
    LanguageInfo { code: "xh", name_en: "Xhosa", name_native: "isiXhosa", name_fa: "خوسایی", rtl: false },
    LanguageInfo { code: "yi", name_en: "Yiddish", name_native: "ייִדיש", name_fa: "ییدیش", rtl: true },
    LanguageInfo { code: "yo", name_en: "Yoruba", name_native: "Yorùbá", name_fa: "یوروبا", rtl: false },
    LanguageInfo { code: "zu", name_en: "Zulu", name_native: "isiZulu", name_fa: "زولو", rtl: false },
];

pub fn find_language(code: &str) -> Option<&'static LanguageInfo> {
    let normalized = normalize_lang_code(code);
    SUPPORTED_LANGUAGES
        .iter()
        .find(|l| l.code.eq_ignore_ascii_case(&normalized))
}

/// Normalizes Google/ISO language codes so comparisons remain reliable.
pub fn normalize_lang_code(code: &str) -> String {
    let lower = code.trim().to_ascii_lowercase();
    match lower.as_str() {
        "auto" | "" => "auto".to_string(),
        "zh" | "zh-cn" | "zh-hans" | "zh-sg" => "zh-CN".to_string(),
        "zh-tw" | "zh-hant" | "zh-hk" => "zh-TW".to_string(),
        "kmr" | "ku-tr" | "ku-latn" => "ku".to_string(),
        "sdh" | "ckb-ir" | "ckb-iq" | "ku-arab" | "sorani" => "ckb".to_string(),
        "pes" | "prs" | "fa-ir" | "fa-af" => "fa".to_string(),
        "iw" => "he".to_string(),
        "jv" => "jw".to_string(),
        "fil" => "tl".to_string(),
        other => other.split('-').next().unwrap_or(other).to_string(),
    }
}

pub fn is_rtl(code: &str) -> bool {
    let norm = normalize_lang_code(code);
    matches!(norm.as_str(), "fa" | "ckb" | "ar" | "ur" | "ps" | "he" | "sd" | "ug" | "yi" | "dv")
}

pub fn display_name_for_prompt(code: &str) -> String {
    if let Some(info) = find_language(code) {
        info.name_en.to_string()
    } else {
        code.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains_over_100_languages_including_kurdish_and_persian() {
        assert!(SUPPORTED_LANGUAGES.len() >= 110);
        assert!(find_language("fa").is_some());
        assert!(find_language("en").is_some());
        assert!(find_language("ckb").is_some());
        assert!(find_language("ku").is_some());
        assert!(find_language("ja").is_some());
        assert!(find_language("sw").is_some());
    }

    #[test]
    fn normalizes_kurdish_and_persian_variants() {
        assert_eq!(normalize_lang_code("ckb-IQ"), "ckb");
        assert_eq!(normalize_lang_code("ku-Arab"), "ckb");
        assert_eq!(normalize_lang_code("kmr"), "ku");
        assert_eq!(normalize_lang_code("fa-IR"), "fa");
        assert_eq!(normalize_lang_code("en-US"), "en");
        assert_eq!(normalize_lang_code("zh-hans"), "zh-CN");
        assert_eq!(normalize_lang_code("iw"), "he");
        assert_eq!(normalize_lang_code("fil"), "tl");
    }

    #[test]
    fn rtl_flags_accurate_for_sorani_and_kurmanji() {
        assert!(is_rtl("fa"));
        assert!(is_rtl("ckb"));
        assert!(is_rtl("ar"));
        assert!(is_rtl("dv"));
        assert!(!is_rtl("ku"));
        assert!(!is_rtl("en"));
    }
}
